use relay_core::{SessionId, SessionSummary};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    ListSessions,
    CreateSession {
        name: String,
        command: Option<String>,
    },
    AttachSession {
        session_id: SessionId,
    },
    DetachSession {
        session_id: SessionId,
    },
    TerminalInput(TerminalInput),
    Resize {
        session_id: SessionId,
        cols: u16,
        rows: u16,
    },
    Ping,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DaemonMessage {
    Hello {
        daemon_version: String,
        protocol: String,
    },
    SessionList {
        sessions: Vec<SessionSummary>,
    },
    SessionCreated {
        session: SessionSummary,
    },
    SessionExited {
        session_id: SessionId,
        exit_code: Option<i32>,
    },
    TerminalOutput(TerminalOutput),
    AgentStatus {
        session_id: SessionId,
        state: AgentState,
    },
    Error {
        code: String,
        message: String,
    },
    Pong,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalInput {
    pub session_id: SessionId,
    /// UTF-8 input bytes (control characters allowed).
    pub data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalOutput {
    pub session_id: SessionId,
    /// Base64-encoded raw PTY output bytes.
    pub data: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentState {
    Idle,
    Thinking,
    RunningTool,
    EditingFile,
    Waiting,
    Planning,
    Executing,
    Completed,
}
