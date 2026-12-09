//! HTTP-level tests: real router, `InMemoryAuthRepo`, no Postgres and no Google.
//! Everything asserted here is contract the BFF depends on — status codes, the
//! `sid` cookie's attributes, and the error `code` strings.

use std::sync::Arc;

use auth::google::GoogleConfig;
use auth::handlers::{router, AppState};
use auth::repo::{AuthRepo, InMemoryAuthRepo};
use auth::throttle::LoginThrottle;
use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

/// Google deliberately unconfigured: that is the owner's current state, and the
/// 503 path is a test, not an afterthought.
fn state(repo: Arc<dyn AuthRepo>) -> Arc<AppState> {
    Arc::new(AppState {
        repo,
        throttle: LoginThrottle::new(),
        google: GoogleConfig {
            client_id: String::new(),
            client_secret: String::new(),
            redirect_url: String::new(),
        },
        session_ttl_days: 30,
        http: auth::handlers::http_client(),
    })
}

fn app(repo: Arc<InMemoryAuthRepo>) -> (axum::Router, Arc<InMemoryAuthRepo>) {
    let as_trait: Arc<dyn AuthRepo> = repo.clone();
    (router(state(as_trait)), repo)
}

struct Reply {
    status: StatusCode,
    body: Value,
    cookies: Vec<String>,
}

impl Reply {
    /// The `sid` cookie exactly as it went out, so its flags can be asserted
    /// rather than assumed.
    fn sid(&self) -> Option<&str> {
        self.cookies
            .iter()
            .find(|c| c.starts_with("sid="))
            .map(|s| s.as_str())
    }

    fn sid_value(&self) -> Option<String> {
        self.sid()?
            .split(';')
            .next()?
            .split_once('=')
            .map(|(_, v)| v.to_string())
    }
}

async fn call(
    app: &axum::Router,
    method: &str,
    path: &str,
    body: Option<Value>,
    cookie: Option<&str>,
) -> Reply {
    let mut req = Request::builder().method(method).uri(path);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    let body = match body {
        Some(v) => {
            req = req.header(header::CONTENT_TYPE, "application/json");
            Body::from(serde_json::to_vec(&v).unwrap())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let cookies = res
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .map(str::to_owned)
        .collect();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    Reply {
        status,
        body,
        cookies,
    }
}

fn register_body(email: &str) -> Value {
    json!({ "email": email, "password": "rahasia-sekali", "display_name": "Bai" })
}

#[tokio::test]
async fn register_login_me_logout_roundtrip() {
    let (app, repo) = app(Arc::new(InMemoryAuthRepo::new()));

    let reg = call(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(register_body("bai@example.com")),
        None,
    )
    .await;
    assert_eq!(reg.status, StatusCode::CREATED, "{:?}", reg.body);
    assert_eq!(reg.body["data"]["user"]["email"], "bai@example.com");
    assert_eq!(reg.body["data"]["user"]["display_name"], "Bai");
    // The response must never echo a hash.
    assert!(reg.body["data"]["user"].get("password_hash").is_none());

    // Registration already logs you in.
    let cookie = reg.sid().expect("sid cookie");
    for flag in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/"] {
        assert!(cookie.contains(flag), "cookie missing {flag}: {cookie}");
    }

    let me = call(
        &app,
        "GET",
        "/api/v1/auth/me",
        None,
        Some(&format!("sid={}", reg.sid_value().unwrap())),
    )
    .await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body["data"]["user"]["email"], "bai@example.com");

    // Logout drops the row and clears the cookie; the same cookie is then 401.
    let out = call(
        &app,
        "POST",
        "/api/v1/auth/logout",
        None,
        Some(&format!("sid={}", reg.sid_value().unwrap())),
    )
    .await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);
    assert_eq!(repo.session_count(), 0);
    assert!(out.sid().expect("clear cookie").contains("Max-Age=0"));

    let stale = call(
        &app,
        "GET",
        "/api/v1/auth/me",
        None,
        Some(&format!("sid={}", reg.sid_value().unwrap())),
    )
    .await;
    assert_eq!(stale.status, StatusCode::UNAUTHORIZED);

    // Password login works independently of the registration session.
    let login = call(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "bai@example.com", "password": "rahasia-sekali" })),
        None,
    )
    .await;
    assert_eq!(login.status, StatusCode::OK, "{:?}", login.body);
    assert!(login.sid().is_some());
    assert_ne!(login.sid_value().unwrap(), reg.sid_value().unwrap());
}

#[tokio::test]
async fn wrong_password_and_unknown_email_answer_the_same_401() {
    let (app, _) = app(Arc::new(InMemoryAuthRepo::new()));
    call(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(register_body("bai@example.com")),
        None,
    )
    .await;

    let wrong = call(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "bai@example.com", "password": "salah-sekali" })),
        None,
    )
    .await;
    let unknown = call(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "nobody@example.com", "password": "salah-sekali" })),
        None,
    )
    .await;

    assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
    assert_eq!(unknown.status, StatusCode::UNAUTHORIZED);
    assert_eq!(wrong.body["error"]["code"], "invalid_credentials");
    // Identical body: no account-enumeration oracle.
    assert_eq!(wrong.body, unknown.body);
    assert!(wrong.sid().is_none());
}

#[tokio::test]
async fn duplicate_email_is_409() {
    let (app, _) = app(Arc::new(InMemoryAuthRepo::new()));
    let first = call(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(register_body("bai@example.com")),
        None,
    )
    .await;
    assert_eq!(first.status, StatusCode::CREATED);

    let dup = call(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(register_body("bai@example.com")),
        None,
    )
    .await;
    assert_eq!(dup.status, StatusCode::CONFLICT, "{:?}", dup.body);
    assert_eq!(dup.body["error"]["code"], "email_taken");

    // citext semantics: case does not create a second account.
    let cased = call(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(register_body("BAI@Example.com")),
        None,
    )
    .await;
    assert_eq!(cased.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn expired_session_is_401() {
    let repo = Arc::new(InMemoryAuthRepo::new());
    let (app, _) = app(repo.clone());
    let reg = call(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(register_body("bai@example.com")),
        None,
    )
    .await;
    let cookie = format!("sid={}", reg.sid_value().unwrap());

    assert_eq!(
        call(&app, "GET", "/api/v1/auth/me", None, Some(&cookie))
            .await
            .status,
        StatusCode::OK
    );

    repo.expire_all_sessions();

    let expired = call(&app, "GET", "/api/v1/auth/me", None, Some(&cookie)).await;
    assert_eq!(expired.status, StatusCode::UNAUTHORIZED);
    assert_eq!(expired.body["error"]["code"], "unauthorized");
}

#[tokio::test]
async fn google_start_without_client_id_is_503_and_health_stays_ok() {
    let (app, _) = app(Arc::new(InMemoryAuthRepo::new()));

    let start = call(&app, "GET", "/api/v1/auth/google/start", None, None).await;
    assert_eq!(
        start.status,
        StatusCode::SERVICE_UNAVAILABLE,
        "{:?}",
        start.body
    );
    assert_eq!(start.body["error"]["code"], "google_not_configured");
    // The message has to say what to set, or the 503 is unactionable.
    assert!(start.body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("GOOGLE_CLIENT_ID"));

    // Callback without credentials must not 500 either.
    let cb = call(
        &app,
        "GET",
        "/api/v1/auth/google/callback?code=x&state=y",
        None,
        None,
    )
    .await;
    assert_eq!(cb.status, StatusCode::SERVICE_UNAVAILABLE);

    // Config absence is not a crash: probes keep passing.
    let health = call(&app, "GET", "/health", None, None).await;
    assert_eq!(health.status, StatusCode::OK);
    assert_eq!(health.body["status"], "ok");
}

#[tokio::test]
async fn login_is_throttled_after_five_failures() {
    let (app, _) = app(Arc::new(InMemoryAuthRepo::new()));
    call(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(register_body("bai@example.com")),
        None,
    )
    .await;

    let attempt = || {
        let app = app.clone();
        async move {
            call(
                &app,
                "POST",
                "/api/v1/auth/login",
                Some(json!({ "email": "bai@example.com", "password": "salah-sekali" })),
                None,
            )
            .await
        }
    };

    for i in 0..5 {
        assert_eq!(
            attempt().await.status,
            StatusCode::UNAUTHORIZED,
            "attempt {i}"
        );
    }
    // Sixth try is refused before the password is even checked.
    let blocked = attempt().await;
    assert_eq!(blocked.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(blocked.body["error"]["code"], "too_many_attempts");

    // The correct password is also refused: the window is on the email, not the
    // attempt, which is the whole point of the throttle.
    let right = call(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "bai@example.com", "password": "rahasia-sekali" })),
        None,
    )
    .await;
    assert_eq!(right.status, StatusCode::TOO_MANY_REQUESTS);
}
