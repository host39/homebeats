//! Wiring and serving of the HTTP app.

pub mod auth;
pub mod bootstrap;
pub mod download;
pub mod library;
pub mod serve;
#[cfg(test)]
pub(crate) mod testing;
