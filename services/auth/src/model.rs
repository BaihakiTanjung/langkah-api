//! Request/response types. No logic here (spec.md §4.1).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The only user shape that ever leaves the service: no hash, no identities.
#[derive(Debug, Clone, Serialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub display_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct RegisterInput {
    pub email: String,
    pub password: String,
    pub display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

/// Minimum viable checks, done at the trust boundary and nowhere else.
/// `ponytail:` no RFC 5322 regex, no disposable-domain list — add when the
/// signup form starts attracting junk.
pub fn normalize_email(email: &str) -> Result<String, &'static str> {
    let email = email.trim();
    if email.len() < 5 || email.len() > 254 || !email.contains('@') {
        return Err("email tidak valid");
    }
    if email.starts_with('@') || email.ends_with('@') || email.contains(char::is_whitespace) {
        return Err("email tidak valid");
    }
    Ok(email.to_string())
}

/// Argon2 has no length limit worth enforcing, but an unauthenticated request
/// must not be able to hand us a 10 MB "password". 8 chars is the floor.
pub fn validate_password(password: &str) -> Result<(), &'static str> {
    if password.len() < 8 {
        return Err("password minimal 8 karakter");
    }
    if password.len() > 512 {
        return Err("password maksimal 512 karakter");
    }
    Ok(())
}
