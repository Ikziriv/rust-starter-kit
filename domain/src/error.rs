use thiserror::Error;

/// Errors produced by the domain and storage layers.
///
/// This type is deliberately framework-agnostic: the HTTP apps map it onto
/// status codes themselves (see each app's error module). Keeping it free of
/// any web-framework types is what lets the same crate back a pure-std
/// server, axum, leptos, etc.
#[derive(Debug, Error)]
pub enum Error {
    #[error("resource not found")]
    NotFound,

    #[error("title must not be empty")]
    InvalidTitle,

    #[error("storage error: {0}")]
    Storage(String),
}

/// Convenience alias used throughout the crate.
pub type Result<T> = std::result::Result<T, Error>;
