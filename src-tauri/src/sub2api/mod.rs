//! Sub2API integration module
//!
//! Provides login, token management, and config synchronization
//! for Sub2API-based services (e.g. mcorgai.com).

pub mod auth;
pub mod client;
pub mod sync;

pub use auth::{Sub2ApiAuth, Sub2ApiKey};
pub use client::Sub2ApiClient;
pub use sync::{SyncTarget, SyncResult};
