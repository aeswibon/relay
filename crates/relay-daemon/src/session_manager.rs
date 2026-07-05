use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Context, Result};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};
use relay_core::{SessionId, SessionKind, SessionState, SessionSummary};
use relay_protocol::{DaemonMessage, TerminalOutput};
use tokio::sync::{broadcast, mpsc, RwLock};
use tracing::{debug, error, warn};

const DEFAULT_COLS: u16 = 120;
const DEFAULT_ROWS: u16 = 36;
const OUTPUT_CHANNEL_CAPACITY: usize = 256;

#[derive(Clone)]
pub struct SessionManager {
    inner: Arc<RwLock<HashMap<SessionId, SessionHandle>>>,
}

struct SessionHandle {
    summary: SessionSummary,
    output_tx: broadcast::Sender<DaemonMessage>,
    input_tx: mpsc::Sender<Vec<u8>>,
    resize_tx: mpsc::Sender<PtySize>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn list(&self) -> Vec<SessionSummary> {
        self.inner
            .read()
            .await
            .values()
            .map(|handle| handle.summary.clone())
            .collect()
    }

    pub async fn create(&self, name: String, command: Option<String>) -> Result<SessionSummary> {
        let session_id = SessionId::new();
        let (output_tx, _) = broadcast::channel(OUTPUT_CHANNEL_CAPACITY);
        let (input_tx, input_rx) = mpsc::channel::<Vec<u8>>(64);
        let (resize_tx, resize_rx) = mpsc::channel::<PtySize>(16);

        let summary = SessionSummary {
            id: session_id.clone(),
            name,
            kind: SessionKind::Shell,
            state: SessionState::Starting,
            cwd: std::env::current_dir()
                .ok()
                .map(|p| p.display().to_string()),
            created_at: chrono::Utc::now(),
        };

        let pty_system = NativePtySystem::default();
        let pair = pty_system
            .openpty(PtySize {
                rows: DEFAULT_ROWS,
                cols: DEFAULT_COLS,
                pixel_width: 0,
                pixel_height: 0,
            })
            .context("open PTY")?;

        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_string());
        let mut cmd = match command {
            Some(script) => {
                let mut builder = CommandBuilder::new(&shell);
                builder.arg("-lc");
                builder.arg(script);
                builder
            }
            None => CommandBuilder::new(&shell),
        };
        cmd.env("TERM", "xterm-256color");

        let mut child = pair
            .slave
            .spawn_command(cmd)
            .context("spawn shell in PTY")?;
        drop(pair.slave);

        let mut reader = pair.master.try_clone_reader().context("clone PTY reader")?;
        let writer = pair.master.take_writer().context("take PTY writer")?;
        let writer = Arc::new(Mutex::new(writer));
        let master = Arc::new(Mutex::new(pair.master));

        let mut running_summary = summary.clone();
        running_summary.state = SessionState::Running;

        let handle = SessionHandle {
            summary: running_summary.clone(),
            output_tx: output_tx.clone(),
            input_tx: input_tx.clone(),
            resize_tx,
        };

        self.inner.write().await.insert(session_id.clone(), handle);

        let read_session_id = session_id.clone();
        let read_output_tx = output_tx.clone();
        tokio::task::spawn_blocking(move || {
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        let msg = DaemonMessage::TerminalOutput(TerminalOutput {
                            session_id: read_session_id.clone(),
                            data: BASE64.encode(&buf[..n]),
                        });
                        let _ = read_output_tx.send(msg);
                    }
                    Err(err) => {
                        error!(%err, "PTY read failed");
                        break;
                    }
                }
            }
        });

        let write_writer = writer.clone();
        tokio::spawn(async move {
            let mut input_rx = input_rx;
            while let Some(bytes) = input_rx.recv().await {
                let write_result = tokio::task::spawn_blocking({
                    let write_writer = write_writer.clone();
                    move || {
                        let mut guard = write_writer.lock().expect("PTY writer lock");
                        guard.write_all(&bytes)
                    }
                })
                .await;

                if let Err(err) = write_result {
                    warn!(%err, "PTY write task failed");
                    break;
                }
                if write_result.unwrap().is_err() {
                    break;
                }
            }
        });

        let resize_master = master.clone();
        tokio::spawn(async move {
            let mut resize_rx = resize_rx;
            while let Some(size) = resize_rx.recv().await {
                let resize_result = tokio::task::spawn_blocking({
                    let resize_master = resize_master.clone();
                    move || {
                        let master = resize_master.lock().expect("PTY master lock");
                        master.resize(size)
                    }
                })
                .await;

                if resize_result.is_err() || resize_result.unwrap().is_err() {
                    warn!("PTY resize failed");
                }
            }
        });

        let manager = self.clone();
        let exit_session_id = session_id.clone();
        let exit_output_tx = output_tx.clone();
        tokio::spawn(async move {
            let exit_code = tokio::task::spawn_blocking(move || {
                child.wait().ok().map(|status| status.exit_code() as i32)
            })
            .await
            .ok()
            .flatten();

            let msg = DaemonMessage::SessionExited {
                session_id: exit_session_id.clone(),
                exit_code,
            };
            let _ = exit_output_tx.send(msg);
            manager.mark_exited(exit_session_id, exit_code).await;
        });

        debug!(session_id = ?session_id, "session created");
        Ok(running_summary)
    }

    pub async fn subscribe(
        &self,
        session_id: &SessionId,
    ) -> Result<broadcast::Receiver<DaemonMessage>> {
        let inner = self.inner.read().await;
        let handle = inner
            .get(session_id)
            .ok_or_else(|| anyhow!("session not found"))?;
        Ok(handle.output_tx.subscribe())
    }

    pub async fn write_input(&self, session_id: &SessionId, data: &str) -> Result<()> {
        let inner = self.inner.read().await;
        let handle = inner
            .get(session_id)
            .ok_or_else(|| anyhow!("session not found"))?;
        handle
            .input_tx
            .send(data.as_bytes().to_vec())
            .await
            .map_err(|_| anyhow!("session input channel closed"))
    }

    pub async fn resize(&self, session_id: &SessionId, cols: u16, rows: u16) -> Result<()> {
        let inner = self.inner.read().await;
        let handle = inner
            .get(session_id)
            .ok_or_else(|| anyhow!("session not found"))?;
        handle
            .resize_tx
            .send(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .await
            .map_err(|_| anyhow!("session resize channel closed"))
    }

    async fn mark_exited(&self, session_id: SessionId, _exit_code: Option<i32>) {
        let mut inner = self.inner.write().await;
        if let Some(handle) = inner.get_mut(&session_id) {
            handle.summary.state = SessionState::Exited;
        }
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}
