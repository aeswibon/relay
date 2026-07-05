//! JSON envelope protocol shared by daemon and iOS client.
//!
//! Designed in Phase 0 so terminal streaming (v0.1) and agent events (v0.6+)
//! use the same framing without breaking clients.

mod envelope;
mod messages;

pub use envelope::{Envelope, ProtocolVersion, PROTOCOL_VERSION};
pub use messages::{AgentState, ClientMessage, DaemonMessage, TerminalInput, TerminalOutput};

#[cfg(test)]
mod tests {
    use super::*;
    use relay_core::SessionId;

    #[test]
    fn round_trip_terminal_output() {
        let msg = DaemonMessage::TerminalOutput(TerminalOutput {
            session_id: SessionId::new(),
            data: "hello\n".into(),
        });
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("terminal_output"));
        let back: DaemonMessage = serde_json::from_str(&json).unwrap();
        assert!(matches!(back, DaemonMessage::TerminalOutput(_)));
    }
}
