//! Google OAuth 2.0 authorization-code + PKCE, and the ID-token claims we
//! trust after verification.
//!
//! Why hand-rolled instead of `openidconnect`: we need exactly two HTTP calls
//! and one JSON parse. That crate pulls a JOSE stack + its own HTTP client for
//! the same three things, and this service already has `reqwest`.
//!
//! `ponytail:` the ID token's signature is NOT checked against Google's JWKS.
//! It does not need to be — `id_token` came back over TLS from Google's token
//! endpoint in exchange for our client secret (the flow RFC 6749 §3.1.3.7
//! describes), so the channel is the proof. Add JWKS verification the moment a
//! token is accepted from anywhere other than that direct response.

use serde::Deserialize;

const AUTH_ENDPOINT: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_ENDPOINT: &str = "https://oauth2.googleapis.com/token";
/// Google's `iss` is either form depending on account type; both are official.
const ISSUERS: [&str; 2] = ["https://accounts.google.com", "accounts.google.com"];

#[derive(Debug, Clone)]
pub struct GoogleConfig {
    pub client_id: String,
    pub client_secret: String,
    pub redirect_url: String,
}

impl GoogleConfig {
    /// Empty client id means "owner has not given us credentials yet". That is
    /// a supported state, not a boot error: `/google/start` answers 503.
    pub fn from_env() -> Self {
        let get = |key: &str| std::env::var(key).unwrap_or_default();
        Self {
            client_id: get("GOOGLE_CLIENT_ID"),
            client_secret: get("GOOGLE_CLIENT_SECRET"),
            redirect_url: get("GOOGLE_REDIRECT_URL"),
        }
    }

    pub fn configured(&self) -> bool {
        // Secret is required too: a client id alone cannot complete the exchange,
        // and failing at the callback is worse than failing at /start.
        !self.client_id.trim().is_empty() && !self.client_secret.trim().is_empty()
    }
}

/// Builds the consent-screen URL. `serde_urlencoded` handles the escaping so a
/// redirect URL with a query string cannot break the request.
pub fn authorize_url(cfg: &GoogleConfig, state: &str, code_challenge: &str) -> String {
    let params = [
        ("client_id", cfg.client_id.as_str()),
        ("redirect_uri", cfg.redirect_url.as_str()),
        ("response_type", "code"),
        ("scope", "openid email profile"),
        ("state", state),
        ("code_challenge", code_challenge),
        ("code_challenge_method", "S256"),
        // Without these Google returns a refresh token prompt we never use.
        ("access_type", "online"),
        ("prompt", "select_account"),
    ];
    format!(
        "{AUTH_ENDPOINT}?{}",
        serde_urlencoded::to_string(params).unwrap_or_default()
    )
}

#[derive(Deserialize)]
struct TokenResponse {
    id_token: String,
}

/// Claims from the ID token that this service actually uses. Everything else in
/// the token is ignored rather than modelled.
#[derive(Debug, Deserialize)]
pub struct IdClaims {
    pub sub: String,
    pub email: String,
    pub email_verified: Option<bool>,
    pub name: Option<String>,
    pub aud: String,
    pub iss: String,
    pub exp: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum GoogleError {
    #[error("google rejected the code exchange: {0}")]
    Exchange(String),
    #[error("id_token is malformed: {0}")]
    Malformed(String),
    #[error("id_token claims rejected: {0}")]
    Claims(&'static str),
    #[error("google unreachable: {0}")]
    Unavailable(String),
}

/// Swaps the authorization code for an ID token, then validates the claims we
/// depend on: signature is implicitly trusted (see module note), but `iss`,
/// `aud` and `exp` are checked because a token minted for another client is a
/// real attack that a TLS-only guarantee does not cover.
pub async fn exchange_code(
    http: &reqwest::Client,
    cfg: &GoogleConfig,
    code: &str,
    code_verifier: &str,
) -> Result<IdClaims, GoogleError> {
    let form = [
        ("grant_type", "authorization_code"),
        ("code", code),
        ("client_id", cfg.client_id.as_str()),
        ("client_secret", cfg.client_secret.as_str()),
        ("redirect_uri", cfg.redirect_url.as_str()),
        ("code_verifier", code_verifier),
    ];

    let resp = http
        .post(TOKEN_ENDPOINT)
        .form(&form)
        .send()
        .await
        .map_err(|e| GoogleError::Unavailable(e.to_string()))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(GoogleError::Exchange(format!("{status}: {body}")));
    }

    let token: TokenResponse = resp
        .json()
        .await
        .map_err(|e| GoogleError::Exchange(e.to_string()))?;

    let claims = decode_id_token(&token.id_token)?;
    validate_claims(&claims, &cfg.client_id)?;
    Ok(claims)
}

/// Splits `header.payload.signature` and base64url-decodes the payload. The
/// signature segment is deliberately not parsed — its integrity comes from the
/// TLS channel it arrived on, and nothing here trusts a token from elsewhere.
fn decode_id_token(id_token: &str) -> Result<IdClaims, GoogleError> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};

    let payload = id_token
        .split('.')
        .nth(1)
        .ok_or_else(|| GoogleError::Malformed("not a JWT".into()))?;
    let bytes = URL_SAFE_NO_PAD
        .decode(payload)
        .map_err(|e| GoogleError::Malformed(e.to_string()))?;
    serde_json::from_slice(&bytes).map_err(|e| GoogleError::Malformed(e.to_string()))
}

fn validate_claims(claims: &IdClaims, client_id: &str) -> Result<(), GoogleError> {
    if !ISSUERS.contains(&claims.iss.as_str()) {
        return Err(GoogleError::Claims("unexpected iss"));
    }
    // `aud` must be us; a token issued for a different client is a confused
    // deputy, not a login.
    if claims.aud != client_id {
        return Err(GoogleError::Claims("aud does not match client id"));
    }
    if claims.exp <= chrono::Utc::now().timestamp() {
        return Err(GoogleError::Claims("id_token expired"));
    }
    if claims.email.is_empty() {
        return Err(GoogleError::Claims("email missing"));
    }
    if claims.email_verified == Some(false) {
        return Err(GoogleError::Claims("email not verified by google"));
    }
    Ok(())
}

/// PKCE S256: `base64url(sha256(verifier))`. The verifier never leaves the
/// browser leg of the flow except in the token POST, so a leaked authorization
/// code alone is useless.
pub fn code_challenge(verifier: &str) -> String {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    use sha2::{Digest, Sha256};
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}
