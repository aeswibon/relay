use std::collections::HashSet;
use std::net::SocketAddr;

use axum::extract::ws::{Message, WebSocket};
use axum::{
    extract::{Query, State, WebSocketUpgrade},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use futures_util::{SinkExt, StreamExt};
use relay_core::SessionId;
use relay_protocol::{ClientMessage, DaemonMessage, Envelope, PROTOCOL_VERSION};
use serde::Deserialize;
use tokio::sync::mpsc;
use tracing::{debug, warn};

use crate::config::ServerConfig;
use crate::session_manager::SessionManager;

#[derive(Clone)]
pub struct AppState {
    pub config: ServerConfig,
    pub sessions: SessionManager,
}

#[derive(Debug, Deserialize)]
pub struct WsAuthQuery {
    pub token: Option<String>,
}

enum Outbound {
    Envelope(Envelope<DaemonMessage>),
    Pong(Vec<u8>),
}

pub async fn run(config: ServerConfig) -> anyhow::Result<()> {
    let state = AppState {
        config: config.clone(),
        sessions: SessionManager::new(),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/ws", get(ws_handler))
        .with_state(state);

    let addr: SocketAddr = config.addr().parse()?;
    tracing::info!(%addr, "relay-daemon listening");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> &'static str {
    "ok"
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(auth): Query<WsAuthQuery>,
    State(state): State<AppState>,
) -> Response {
    if !state.config.auth.verify(auth.token.as_deref()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    ws.on_upgrade(move |socket| handle_socket(socket, state))
        .into_response()
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    if let Err(err) = handle_socket_inner(socket, state).await {
        warn!(%err, "websocket session ended with error");
    }
}

async fn handle_socket_inner(socket: WebSocket, state: AppState) -> anyhow::Result<()> {
    let (mut ws_tx, mut ws_rx) = socket.split();
    let (out_tx, mut out_rx) = mpsc::channel::<Outbound>(256);
    let mut attached: HashSet<SessionId> = HashSet::new();
    let mut server_seq: u64 = 0;

    let hello = Envelope::new(
        server_seq,
        DaemonMessage::Hello {
            daemon_version: env!("CARGO_PKG_VERSION").to_string(),
            protocol: PROTOCOL_VERSION.to_string(),
        },
    );
    server_seq += 1;
    out_tx.send(Outbound::Envelope(hello)).await?;

    let writer = tokio::spawn(async move {
        while let Some(outbound) = out_rx.recv().await {
            let result = match outbound {
                Outbound::Envelope(envelope) => {
                    let json = match serde_json::to_string(&envelope) {
                        Ok(json) => json,
                        Err(_) => continue,
                    };
                    ws_tx.send(Message::Text(json.into())).await
                }
                Outbound::Pong(payload) => ws_tx.send(Message::Pong(payload.into())).await,
            };
            if result.is_err() {
                break;
            }
        }
    });

    while let Some(frame) = ws_rx.next().await {
        let frame = frame?;
        match frame {
            Message::Text(text) => {
                handle_client_text(&state, &mut attached, &out_tx, &mut server_seq, &text).await?;
            }
            Message::Close(_) => break,
            Message::Ping(payload) => {
                out_tx.send(Outbound::Pong(payload.to_vec())).await?;
            }
            Message::Pong(_) | Message::Binary(_) => {}
        }
    }

    drop(out_tx);
    let _ = writer.await;
    Ok(())
}

async fn handle_client_text(
    state: &AppState,
    attached: &mut HashSet<SessionId>,
    out_tx: &mpsc::Sender<Outbound>,
    server_seq: &mut u64,
    text: &str,
) -> anyhow::Result<()> {
    let envelope: Envelope<ClientMessage> = serde_json::from_str(text)
        .map_err(|err| anyhow::anyhow!("invalid client envelope: {err}"))?;

    match envelope.msg {
        ClientMessage::Ping => {
            *server_seq += 1;
            out_tx
                .send(Outbound::Envelope(Envelope::new(
                    *server_seq,
                    DaemonMessage::Pong,
                )))
                .await?;
        }
        ClientMessage::ListSessions => {
            let sessions = state.sessions.list().await;
            *server_seq += 1;
            out_tx
                .send(Outbound::Envelope(Envelope::new(
                    *server_seq,
                    DaemonMessage::SessionList { sessions },
                )))
                .await?;
        }
        ClientMessage::CreateSession { name, command } => {
            match state.sessions.create(name, command).await {
                Ok(session) => {
                    let session_id = session.id.clone();
                    *server_seq += 1;
                    out_tx
                        .send(Outbound::Envelope(Envelope::new(
                            *server_seq,
                            DaemonMessage::SessionCreated { session },
                        )))
                        .await?;
                    attach_session(state, attached, &session_id, out_tx.clone()).await?;
                }
                Err(err) => {
                    *server_seq += 1;
                    out_tx
                        .send(Outbound::Envelope(Envelope::new(
                            *server_seq,
                            error_message("create_failed", err.to_string()),
                        )))
                        .await?;
                }
            }
        }
        ClientMessage::AttachSession { session_id } => {
            if let Err(err) = attach_session(state, attached, &session_id, out_tx.clone()).await {
                *server_seq += 1;
                out_tx
                    .send(Outbound::Envelope(Envelope::new(
                        *server_seq,
                        error_message("attach_failed", err.to_string()),
                    )))
                    .await?;
            }
        }
        ClientMessage::DetachSession { session_id } => {
            attached.remove(&session_id);
        }
        ClientMessage::TerminalInput(input) => {
            if let Err(err) = state
                .sessions
                .write_input(&input.session_id, &input.data)
                .await
            {
                *server_seq += 1;
                out_tx
                    .send(Outbound::Envelope(Envelope::new(
                        *server_seq,
                        error_message("input_failed", err.to_string()),
                    )))
                    .await?;
            }
        }
        ClientMessage::Resize {
            session_id,
            cols,
            rows,
        } => {
            if let Err(err) = state.sessions.resize(&session_id, cols, rows).await {
                *server_seq += 1;
                out_tx
                    .send(Outbound::Envelope(Envelope::new(
                        *server_seq,
                        error_message("resize_failed", err.to_string()),
                    )))
                    .await?;
            }
        }
    }

    Ok(())
}

async fn attach_session(
    state: &AppState,
    attached: &mut HashSet<SessionId>,
    session_id: &SessionId,
    out_tx: mpsc::Sender<Outbound>,
) -> anyhow::Result<()> {
    if !attached.insert(session_id.clone()) {
        return Ok(());
    }

    let mut rx = state.sessions.subscribe(session_id).await?;
    let session_id = session_id.clone();
    tokio::spawn(async move {
        let mut server_seq = 0u64;
        loop {
            match rx.recv().await {
                Ok(msg) => {
                    server_seq += 1;
                    if out_tx
                        .send(Outbound::Envelope(Envelope::new(server_seq, msg)))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                    debug!(skipped, "client lagged on session output");
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
        let _ = session_id;
    });

    Ok(())
}

fn error_message(code: &str, message: String) -> DaemonMessage {
    DaemonMessage::Error {
        code: code.to_string(),
        message,
    }
}
