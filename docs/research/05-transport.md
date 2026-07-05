# Transport — WebSockets and QUIC

## Phase 1: WebSocket

**Why WebSocket first:**

- Native on iOS: `URLSessionWebSocketTask`
- Native on Rust: `axum` + `tokio-tungstenite`
- Firewall-friendly (single HTTP upgrade)
- Bidirectional, low latency for keystrokes

## Connection flow (v0.1 dev)

```
iOS ──HTTP upgrade──► ws://127.0.0.1:8765/ws
                      Header: Authorization: Bearer <dev-token>
```

Production (Phase 5): `wss://` with TLS + client cert or signed challenge.

## Message framing

One WebSocket **text** frame = one JSON `Envelope`:

```json
{"v":1,"seq":1,"ts":...,"msg":{"type":"terminal_input","session_id":"...","data":"..."}}
```

Rules:

- `seq` monotonic per direction for dedup/debug
- Max frame size: 1 MB (configurable) — large paste split across frames later
- Ping/pong: WebSocket native + app-level `Ping`/`Pong` messages every 30s

## Axum server sketch

```rust
Router::new()
    .route("/ws", get(ws_handler))
    .route("/health", get(|| async { "ok" }))
```

One connection can multiplex many sessions (preferred) vs one WS per session (simpler v0.1 — **start one WS, many sessions**).

## Backpressure

Fast PTY output + slow phone:

- Tokio channel per connection with bounded capacity (e.g. 256 messages)
- Drop policy: never drop input; for output, coalesce terminal chunks or disconnect with warning

## QUIC (future)

| WebSocket | QUIC |
|-----------|------|
| TCP head-of-line blocking | Independent streams |
| HTTP/1.1 upgrade | UDP + TLS 1.3 native |
| URLSession support | Needs Network.framework or third-party |

**Decision:** WebSocket through v1.0. Evaluate QUIC when mobile roaming pain is validated.

## Relay implications

1. Phase 1 endpoint: `GET /ws` on localhost:8765
2. JSON text frames only in v0.1
3. Dev token in env `RELAY_DEV_TOKEN` until Phase 5
4. Implement reconnect: client resends `ListSessions` + `AttachSession` on open
5. Protocol version in `Hello` message — client rejects mismatch
