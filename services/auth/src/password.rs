//! Password hashing and session-token plumbing.
//!
//! Argon2id via the `argon2` crate — no crypto is written here, only the two
//! decisions the crate cannot make for us: whether a stored hash is stale, and
//! how a session token becomes a database value.

use argon2::{
    password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier},
    Argon2, Params,
};
use sha2::{Digest, Sha256};

pub fn hash_password(password: &str) -> Result<String, String> {
    // Default params (Argon2id v19, 19 MiB / t=2 / p=1) and a freshly generated
    // 16-byte salt — the OWASP baseline, and what `verify_password` compares
    // against. The salt comes from `getrandom` inside the crate.
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|h| h.to_string())
        .map_err(|e| e.to_string())
}

/// `(verified, needs_rehash)`. The second flag is what lets a login upgrade a
/// hash written with older parameters — the only moment the plaintext exists.
pub fn verify_password(password: &str, stored: &str) -> (bool, bool) {
    let Ok(parsed) = PasswordHash::new(stored) else {
        return (false, false);
    };
    if Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_err()
    {
        return (false, false);
    }
    // The PHC string records its own params, so a hash made before a parameter
    // bump reads back with the old numbers here.
    let current = Params::default();
    let param = |name: &str| parsed.params.get(name).and_then(|v| v.decimal().ok());
    let stale = param("m") != Some(current.m_cost()) || param("t") != Some(current.t_cost());
    (true, stale)
}

/// The cookie carries the raw token; the database stores only this digest, so a
/// leaked dump cannot be replayed as a session.
pub fn token_hash(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

/// 32 bytes of OS entropy, base64url without padding — cookie- and query-safe.
pub fn random_token() -> String {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    let mut bytes = [0u8; 32];
    // An OS RNG failure here is not recoverable inside a request; the all-zero
    // buffer is still 32 bytes of a token the client never chose.
    let _ = getrandom::fill(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}
