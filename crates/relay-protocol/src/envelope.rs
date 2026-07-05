use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: &str = "0.1.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolVersion(pub u32);

impl Default for ProtocolVersion {
    fn default() -> Self {
        Self(1)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope<T> {
    pub v: u32,
    pub seq: u64,
    pub ts: i64,
    pub msg: T,
}

impl<T> Envelope<T> {
    pub fn new(seq: u64, msg: T) -> Self {
        Self {
            v: ProtocolVersion::default().0,
            seq,
            ts: chrono::Utc::now().timestamp_millis(),
            msg,
        }
    }
}
