//! HTTP surface. Handlers extract, delegate, and shape — no SQL, no hashing.
//!
//! Session transport is the `sid` cookie the spec already plans for (§4.4): the
//! BFF forwards it as an internal header and services never see the raw cookie.
//! There is no separate `/internal/v1/session` endpoint because `GET /me` is the
//! same query — one less route, one less contract to keep in sync.

use std::sync::Arc;
use std::time::Duration;

use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{Duration as ChronoDuration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::error::ApiError;
use crate::google::{self, GoogleConfig};
use crate::model::{normalize_email, validate_password, LoginInput, RegisterInput, User};
use crate::password::{hash_password, random_token, token_hash, verify_password};
use crate::repo::{AuthRepo, RepoError};
use crate::throttle::LoginThrottle;

const SID: &str = "sid";
/// Holds `<state>.<pkce_verifier>` for the 10 minutes the user is on Google's
/// consent screen. A cookie rather than a table: no cleanup job, no migration,
/// and it is bound to the same browser that started the flow.
const OAUTH_COOKIE: &str = "oidc_flow";
/// The browser only ever sees the BFF routes (`/api/auth/google/*`), never the
/// internal `/api/v1/auth/google/*`. A cookie scoped to the internal path is
/// therefore never sent back on the callback, and the flow dies with
/// `invalid_state`. Derive the scope from the configured public redirect URL so
/// the cookie path always matches what the browser actually requests.
fn oauth_cookie_path(cfg: &GoogleConfig) -> String {
    // ponytail: string slicing, not a URL crate. The redirect URL is one we
    // configure ourselves and it is a plain https URL with a path; pulling in
    // `url` for this would need a Cargo.lock update we cannot do locally.
    // Ceiling: a redirect URL with a query string or fragment would need real
    // parsing. Upgrade to `url::Url` if GOOGLE_REDIRECT_URL ever grows one.
    let after_scheme = cfg
        .redirect_url
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(&cfg.redirect_url);
    let path = match after_scheme.find('/') {
        Some(i) => &after_scheme[i..],
        None => "",
    };
    let path = path.split(['?', '#']).next().unwrap_or("");
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return "/api/auth/google".to_string();
    }
    // Scope to the parent of the callback so both /start and /callback match.
    match trimmed.rfind('/') {
        Some(0) | None => trimmed.to_string(),
        Some(i) => trimmed[..i].to_string(),
    }
}
const OAUTH_TTL_SECS: i64 = 600;

pub struct AppState {
    pub repo: Arc<dyn AuthRepo>,
    pub throttle: LoginThrottle,
    pub google: GoogleConfig,
    pub session_ttl_days: i64,
    pub http: reqwest::Client,
}

pub type SharedState = Arc<AppState>;

#[derive(Serialize)]
pub struct Envelope<T> {
    data: T,
    meta: Option<serde_json::Value>,
}

impl<T> Envelope<T> {
    fn data(data: T) -> Self {
        Self { data, meta: None }
    }
}

/// `HttpOnly` so JS cannot read it, `Secure` so it never travels in clear,
/// `SameSite=Lax` so a cross-site POST cannot carry it (spec.md §4.4).
fn session_cookie(token: &str, max_age_secs: i64) -> String {
    format!("{SID}={token}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age={max_age_secs}")
}

fn cleared_session_cookie() -> String {
    format!("{SID}=; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=0")
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.to_string())
}

fn user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.chars().take(256).collect())
}

/// Creates the session row and returns the raw token for the cookie. The row
/// only ever holds the digest, so this is the one place the plaintext exists.
async fn start_session(
    state: &AppState,
    user: &User,
    headers: &HeaderMap,
    ip: Option<String>,
) -> Result<String, ApiError> {
    let token = random_token();
    let expires = Utc::now() + ChronoDuration::days(state.session_ttl_days);
    state
        .repo
        .create_session(
            user.id,
            &token_hash(&token),
            expires,
            user_agent(headers).as_deref(),
            ip.as_deref(),
        )
        .await
        .map_err(|e| repo_err(e, "create session"))?;
    Ok(token)
}

fn repo_err(e: RepoError, what: &str) -> ApiError {
    match e {
        RepoError::EmailTaken => {
            ApiError::new(StatusCode::CONFLICT, "email_taken", "email sudah terdaftar")
        }
        RepoError::Db(msg) => ApiError::internal(format!("{what}: {msg}")),
    }
}

/// 201 + session cookie, so the client does not have to immediately log in.
pub async fn register(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Json(body): Json<RegisterInput>,
) -> Result<Response, ApiError> {
    let email =
        normalize_email(&body.email).map_err(|m| ApiError::bad_request("invalid_email", m))?;
    validate_password(&body.password).map_err(|m| ApiError::bad_request("invalid_password", m))?;

    let hash = hash_password(&body.password).map_err(ApiError::internal)?;
    let user = state
        .repo
        .create_user(&email, Some(&hash), body.display_name.as_deref())
        .await
        .map_err(|e| repo_err(e, "create user"))?;

    // Mirrors `auth.identities`: the password provider's subject is the user id,
    // because (unlike Google) there is no external account to point at.
    state
        .repo
        .link_identity(user.id, "password", &user.id.to_string())
        .await
        .map_err(|e| repo_err(e, "link identity"))?;

    let token = start_session(&state, &user, &headers, None).await?;
    let ttl = state.session_ttl_days * 24 * 3600;

    let mut response = (
        StatusCode::CREATED,
        Json(Envelope::data(json!({ "user": user }))),
    )
        .into_response();
    insert_set_cookie(&mut response, &session_cookie(&token, ttl))?;
    Ok(response)
}

pub async fn login(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Json(body): Json<LoginInput>,
) -> Result<Response, ApiError> {
    // Throttle before any work: a blocked attacker must not make us burn an
    // Argon2 verification (65 MiB of memory) or reveal whether the email exists.
    if state.throttle.is_blocked(&body.email) {
        return Err(ApiError::too_many_requests());
    }

    let creds = state
        .repo
        .credentials_by_email(body.email.trim())
        .await
        .map_err(|e| repo_err(e, "credentials"))?;

    let Some(creds) = creds else {
        // Count the miss and answer with the same 401 a wrong password gets.
        state.throttle.record_failure(&body.email);
        return Err(ApiError::invalid_credentials());
    };

    // A Google-only account has no hash: answer 401, not 500, and still count it.
    let Some(stored) = creds.password_hash.as_deref() else {
        state.throttle.record_failure(&body.email);
        return Err(ApiError::invalid_credentials());
    };

    let (ok, stale) = verify_password(&body.password, stored);
    if !ok {
        state.throttle.record_failure(&body.email);
        return Err(ApiError::invalid_credentials());
    }
    state.throttle.record_success(&body.email);

    // Rehash-on-login: parameters may have moved since this hash was written,
    // and this is the only point where the plaintext is available to redo it.
    if stale {
        match hash_password(&body.password) {
            Ok(fresh) => {
                if let Err(e) = state.repo.set_password_hash(creds.user.id, &fresh).await {
                    // The login itself already succeeded; a failed upgrade must
                    // not fail the request.
                    tracing::warn!(error = %e, "rehash-on-login failed");
                }
            }
            Err(e) => tracing::warn!(error = %e, "rehash-on-login failed"),
        }
    }

    let token = start_session(&state, &creds.user, &headers, None).await?;
    let ttl = state.session_ttl_days * 24 * 3600;

    let mut response = Json(Envelope::data(json!({ "user": creds.user }))).into_response();
    insert_set_cookie(&mut response, &session_cookie(&token, ttl))?;
    Ok(response)
}

pub async fn logout(
    State(state): State<SharedState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    if let Some(token) = cookie_value(&headers, SID) {
        // Deleting an unknown token is not an error: logout must be idempotent.
        state
            .repo
            .delete_session(&token_hash(&token))
            .await
            .map_err(|e| repo_err(e, "delete session"))?;
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    insert_set_cookie(&mut response, &cleared_session_cookie())?;
    Ok(response)
}

pub async fn me(
    State(state): State<SharedState>,
    headers: HeaderMap,
) -> Result<Json<Envelope<serde_json::Value>>, ApiError> {
    let user = require_session(&state, &headers).await?;
    Ok(Json(Envelope::data(json!({ "user": user }))))
}

async fn require_session(state: &AppState, headers: &HeaderMap) -> Result<User, ApiError> {
    let token = cookie_value(headers, SID).ok_or_else(ApiError::unauthorized)?;
    state
        .repo
        .user_by_session(&token_hash(&token))
        .await
        .map_err(|e| repo_err(e, "session lookup"))?
        .ok_or_else(ApiError::unauthorized)
}

/// 302 to Google's consent screen, with `state` + PKCE verifier parked in a
/// short-lived cookie. First line of defence: no client id means the owner has
/// not wired Google up yet, which is a 503, never a crash.
pub async fn google_start(State(state): State<SharedState>) -> Result<Response, ApiError> {
    if !state.google.configured() {
        return Err(ApiError::google_not_configured());
    }

    let flow_state = random_token();
    // 48 bytes of entropy for the verifier: PKCE requires 43..128 chars and the
    // base64url form is what the token endpoint will be handed back.
    let verifier = random_token();
    let url = google::authorize_url(
        &state.google,
        &flow_state,
        &google::code_challenge(&verifier),
    );

    let cookie = format!(
        "{OAUTH_COOKIE}={flow_state}.{verifier}; HttpOnly; Secure; SameSite=Lax; Path={}; Max-Age={OAUTH_TTL_SECS}",
        oauth_cookie_path(&state.google)
    );
    let mut response = StatusCode::FOUND.into_response();
    response.headers_mut().insert(
        header::LOCATION,
        HeaderValue::from_str(&url).map_err(ApiError::internal)?,
    );
    insert_set_cookie(&mut response, &cookie)?;
    Ok(response)
}

#[derive(Deserialize)]
pub struct CallbackParams {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// `code` → token → id_token claims → local account → session → `/`.
pub async fn google_callback(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Query(params): Query<CallbackParams>,
) -> Result<Response, ApiError> {
    if !state.google.configured() {
        return Err(ApiError::google_not_configured());
    }
    if let Some(err) = params.error.as_deref() {
        // The user pressed "cancel" on the consent screen; not a server fault.
        return Err(ApiError::bad_request("google_denied", err));
    }
    let (Some(code), Some(got_state)) = (params.code, params.state) else {
        return Err(ApiError::bad_request(
            "invalid_callback",
            "code dan state wajib ada",
        ));
    };

    // CSRF guard: the state we minted must be the state we get back, and the
    // verifier must come from the same browser.
    let flow = cookie_value(&headers, OAUTH_COOKIE).ok_or_else(|| {
        ApiError::bad_request("invalid_state", "cookie oauth tidak ada atau kedaluwarsa")
    })?;
    let (want_state, verifier) = flow
        .split_once('.')
        .ok_or_else(|| ApiError::bad_request("invalid_state", "cookie oauth rusak"))?;
    if want_state != got_state {
        return Err(ApiError::bad_request("invalid_state", "state tidak cocok"));
    }

    let claims = google::exchange_code(&state.http, &state.google, &code, verifier)
        .await
        .map_err(|e| ApiError::new(StatusCode::UNAUTHORIZED, "google_failed", e.to_string()))?;

    let user = upsert_google_user(&state, &claims).await?;
    let token = start_session(&state, &user, &headers, None).await?;
    let ttl = state.session_ttl_days * 24 * 3600;

    let mut response = StatusCode::FOUND.into_response();
    response
        .headers_mut()
        .insert(header::LOCATION, HeaderValue::from_static("/"));
    insert_set_cookie(&mut response, &session_cookie(&token, ttl))?;
    // The flow cookie has done its job; clearing it keeps a replay from reusing
    // the same verifier.
    insert_set_cookie(&mut response, &cleared_oauth_cookie(&state.google))?;
    Ok(response)
}

/// Find-or-create by Google `sub`, then by email.
///
/// The second lookup matters: an owner who registered with a password and later
/// clicks "login with Google" must land in the *same* account, not a twin. The
/// email is trustworthy here because `validate_claims` rejected unverified ones.
async fn upsert_google_user(state: &AppState, claims: &google::IdClaims) -> Result<User, ApiError> {
    if let Some(user) = state
        .repo
        .user_by_identity("google", &claims.sub)
        .await
        .map_err(|e| repo_err(e, "identity lookup"))?
    {
        return Ok(user);
    }

    let user = match state
        .repo
        .credentials_by_email(&claims.email)
        .await
        .map_err(|e| repo_err(e, "email lookup"))?
    {
        Some(existing) => existing.user,
        None => state
            .repo
            .create_user(
                &claims.email,
                // No password: this account is Google-only until it sets one.
                None,
                claims.name.as_deref(),
            )
            .await
            .map_err(|e| repo_err(e, "create google user"))?,
    };

    state
        .repo
        .link_identity(user.id, "google", &claims.sub)
        .await
        // A concurrent callback for the same sub is the only way this fires; the
        // account already exists, so the login can proceed.
        .unwrap_or_else(|e| tracing::warn!(error = %e, "link google identity failed"));

    Ok(user)
}

fn cleared_oauth_cookie(cfg: &GoogleConfig) -> String {
    format!(
        "{OAUTH_COOKIE}=; HttpOnly; Secure; SameSite=Lax; Path={}; Max-Age=0",
        oauth_cookie_path(cfg)
    )
}

fn insert_set_cookie(response: &mut Response, cookie: &str) -> Result<(), ApiError> {
    response.headers_mut().append(
        header::SET_COOKIE,
        HeaderValue::from_str(cookie).map_err(ApiError::internal)?,
    );
    Ok(())
}

pub fn router(state: SharedState) -> Router {
    Router::new()
        .route(
            "/health",
            get(|| async { langkah_common::health("auth").await }),
        )
        .route("/api/v1/auth/register", post(register))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/auth/me", get(me))
        .route("/api/v1/auth/google/start", get(google_start))
        .route("/api/v1/auth/google/callback", get(google_callback))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state)
}

/// Shared by `main` and the tests so both build the client the same way.
///
/// `rustls-no-provider` means no CryptoProvider is compiled in by default, so
/// one has to be installed before the first https request. Idempotent: the
/// second install returns Err and is ignored.
pub fn http_client() -> reqwest::Client {
    // `ring` over `aws-lc-rs` because the latter needs cmake+nasm in the build
    // image. rustls 0.23.48 deprecates ring's provider for lacking post-quantum
    // key exchange — acceptable for one outbound call to Google, and the
    // upgrade is a feature flag once the build image can carry aws-lc-sys.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap_or_default()
}
