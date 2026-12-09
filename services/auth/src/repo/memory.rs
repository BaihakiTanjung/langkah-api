//! In-memory backend: the test double for the HTTP tests, and the reason the
//! flow can be asserted without a database.

use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{AuthRepo, Credentials, RepoError, RepoResult};
use crate::model::User;

#[derive(Default)]
pub struct InMemoryAuthRepo {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    users: Vec<(User, Option<String>)>,
    identities: Vec<(Uuid, String, String)>,
    /// `(token_hash, user_id, expires_at)`
    sessions: Vec<(Vec<u8>, Uuid, DateTime<Utc>)>,
}

impl InMemoryAuthRepo {
    pub fn new() -> Self {
        Self::default()
    }

    /// Test-only knob so the expiry test does not have to wait 30 days.
    pub fn expire_all_sessions(&self) {
        let mut inner = self.inner.lock().expect("lock");
        for row in inner.sessions.iter_mut() {
            row.2 = Utc::now() - chrono::Duration::seconds(1);
        }
    }

    pub fn session_count(&self) -> usize {
        self.inner.lock().expect("lock").sessions.len()
    }
}

fn find_user(inner: &Inner, id: Uuid) -> Option<User> {
    inner
        .users
        .iter()
        .find(|(u, _)| u.id == id)
        .map(|(u, _)| u.clone())
}

#[async_trait]
impl AuthRepo for InMemoryAuthRepo {
    async fn create_user(
        &self,
        email: &str,
        password_hash: Option<&str>,
        display_name: Option<&str>,
    ) -> RepoResult<User> {
        let mut inner = self.inner.lock().expect("lock");
        if inner
            .users
            .iter()
            .any(|(u, _)| u.email.eq_ignore_ascii_case(email))
        {
            return Err(RepoError::EmailTaken);
        }
        let user = User {
            id: Uuid::new_v4(),
            email: email.to_owned(),
            display_name: display_name.map(str::to_owned),
            created_at: Utc::now(),
        };
        inner
            .users
            .push((user.clone(), password_hash.map(str::to_owned)));
        Ok(user)
    }

    async fn link_identity(
        &self,
        user_id: Uuid,
        provider: &str,
        provider_subject: &str,
    ) -> RepoResult<()> {
        let mut inner = self.inner.lock().expect("lock");
        // Mirrors the DB unique constraint rather than silently allowing a
        // duplicate that Postgres would have rejected.
        if inner
            .identities
            .iter()
            .any(|(_, p, s)| p == provider && s == provider_subject)
        {
            return Err(RepoError::Db("duplicate identity".into()));
        }
        inner
            .identities
            .push((user_id, provider.to_owned(), provider_subject.to_owned()));
        Ok(())
    }

    async fn user_by_identity(
        &self,
        provider: &str,
        provider_subject: &str,
    ) -> RepoResult<Option<User>> {
        let inner = self.inner.lock().expect("lock");
        Ok(inner
            .identities
            .iter()
            .find(|(_, p, s)| p == provider && s == provider_subject)
            .and_then(|(uid, _, _)| find_user(&inner, *uid)))
    }

    async fn credentials_by_email(&self, email: &str) -> RepoResult<Option<Credentials>> {
        let inner = self.inner.lock().expect("lock");
        Ok(inner
            .users
            .iter()
            .find(|(u, _)| u.email.eq_ignore_ascii_case(email))
            .map(|(u, h)| Credentials {
                user: u.clone(),
                password_hash: h.clone(),
            }))
    }

    async fn set_password_hash(&self, user_id: Uuid, hash: &str) -> RepoResult<()> {
        let mut inner = self.inner.lock().expect("lock");
        let row = inner
            .users
            .iter_mut()
            .find(|(u, _)| u.id == user_id)
            .ok_or_else(|| RepoError::Db("user vanished".into()))?;
        row.1 = Some(hash.to_owned());
        Ok(())
    }

    async fn create_session(
        &self,
        user_id: Uuid,
        token_hash: &[u8],
        expires_at: DateTime<Utc>,
        _user_agent: Option<&str>,
        _ip: Option<&str>,
    ) -> RepoResult<()> {
        self.inner
            .lock()
            .expect("lock")
            .sessions
            .push((token_hash.to_vec(), user_id, expires_at));
        Ok(())
    }

    async fn user_by_session(&self, token_hash: &[u8]) -> RepoResult<Option<User>> {
        let inner = self.inner.lock().expect("lock");
        let now = Utc::now();
        Ok(inner
            .sessions
            .iter()
            .find(|(h, _, exp)| h == token_hash && *exp > now)
            .and_then(|(_, uid, _)| find_user(&inner, *uid)))
    }

    async fn delete_session(&self, token_hash: &[u8]) -> RepoResult<()> {
        let mut inner = self.inner.lock().expect("lock");
        inner.sessions.retain(|(h, _, _)| h != token_hash);
        Ok(())
    }
}
