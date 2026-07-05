use std::time::Duration;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use futures_util::{SinkExt, StreamExt};
use relay_protocol::{ClientMessage, DaemonMessage, Envelope};
use tokio_tungstenite::{connect_async, tungstenite::Message};

#[tokio::test]
async fn websocket_creates_session_and_streams_output() {
    std::env::set_var("RELAY_DEV_TOKEN", "test-token");

    let port = pick_port();
    let config = relay_daemon::config::ServerConfig {
        bind: "127.0.0.1".to_string(),
        port,
        auth: relay_daemon::auth::DevAuth::from_env(),
    };

    let server = tokio::spawn(async move {
        relay_daemon::server::run(config).await.expect("server run");
    });

    tokio::time::sleep(Duration::from_millis(150)).await;

    let url = format!("ws://127.0.0.1:{port}/ws?token=test-token");
    let (mut ws, _) = connect_async(url)
        .await
        .expect("websocket connect should succeed");

    let hello = recv_daemon(&mut ws).await;
    assert!(matches!(hello.msg, DaemonMessage::Hello { .. }));

    send_client(
        &mut ws,
        1,
        ClientMessage::CreateSession {
            name: "smoke".into(),
            command: Some("echo relay-phase1".into()),
        },
    )
    .await;

    let mut saw_created = false;
    let mut saw_output = false;

    for _ in 0..30 {
        let msg = recv_daemon(&mut ws).await;
        match msg.msg {
            DaemonMessage::SessionCreated { .. } => saw_created = true,
            DaemonMessage::TerminalOutput(output) => {
                let bytes = BASE64.decode(output.data).expect("base64 output");
                let text = String::from_utf8_lossy(&bytes);
                if text.contains("relay-phase1") {
                    saw_output = true;
                    break;
                }
            }
            _ => {}
        }
    }

    server.abort();

    assert!(saw_created, "expected SessionCreated");
    assert!(
        saw_output,
        "expected terminal output containing relay-phase1"
    );
}

fn pick_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .expect("ephemeral port")
        .local_addr()
        .expect("local addr")
        .port()
}

async fn send_client(
    ws: &mut tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
    seq: u64,
    msg: ClientMessage,
) {
    let envelope = Envelope::new(seq, msg);
    let json = serde_json::to_string(&envelope).expect("serialize client message");
    ws.send(Message::Text(json.into())).await.expect("send");
}

async fn recv_daemon(
    ws: &mut tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
) -> Envelope<DaemonMessage> {
    loop {
        let frame = ws.next().await.expect("socket open").expect("frame");
        if let Message::Text(text) = frame {
            return serde_json::from_str(&text).expect("daemon envelope");
        }
    }
}
