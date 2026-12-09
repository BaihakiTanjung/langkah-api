//! Auth service library — the whole flow lives here so it can be tested against
//! `InMemoryAuthRepo` without a database or Google.

pub mod error;
pub mod google;
pub mod handlers;
pub mod model;
pub mod password;
pub mod repo;
pub mod throttle;
