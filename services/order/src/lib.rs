//! Order service library — the checkout flow lives here so it can be tested
//! without a DB or a live catalog.

pub mod catalog_client;
pub mod checkout;
pub mod error;
pub mod handlers;
pub mod model;
pub mod repo;
