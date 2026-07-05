use thiserror::Error;

#[derive(Debug, Error)]
pub enum RelayError {
    #[error("session not found: {0}")]
    SessionNotFound(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
}
