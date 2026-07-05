//! Shared domain types for Relay daemon and clients.

mod error;
mod ids;
mod session;

pub use error::RelayError;
pub use ids::{DeviceId, SessionId};
pub use session::{SessionKind, SessionState, SessionSummary};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_id_generates_unique() {
        assert_ne!(SessionId::new(), SessionId::new());
    }
}
