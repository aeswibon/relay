# Phase 1 — Relay Daemon

Mac background service: spawn PTY sessions and stream I/O over WebSocket.

## Run locally

```bash
make run
# or
RELAY_DEV_TOKEN=relay-dev ./scripts/dev-daemon.sh
```

Defaults:

| Setting | Value |
|---------|-------|
| Bind | `127.0.0.1:8765` |
| Auth | Query `?token=` must match `RELAY_DEV_TOKEN` (default `relay-dev`) |
| Health | `GET http://127.0.0.1:8765/health` |

## WebSocket protocol

Connect to `ws://127.0.0.1:8765/ws?token=relay-dev`.

On connect the daemon sends `Hello`. Client messages use JSON envelopes:

```json
{"v":1,"seq":1,"ts":0,"msg":{"type":"create_session","name":"dev","command":"htop"}}
```

### Client → daemon

| Message | Purpose |
|---------|---------|
| `list_sessions` | List active sessions |
| `create_session` | Spawn PTY (`command` optional, runs `$SHELL` if omitted) |
| `attach_session` | Subscribe to session output |
| `detach_session` | Unsubscribe |
| `terminal_input` | Write bytes to PTY stdin |
| `resize` | Update PTY rows/cols |
| `ping` | App-level keepalive |

### Daemon → client

| Message | Purpose |
|---------|---------|
| `hello` | Version handshake |
| `session_list` | Session summaries |
| `session_created` | New session metadata |
| `session_exited` | Child process exited |
| `terminal_output` | Base64-encoded PTY bytes |
| `error` | Request failed |
| `pong` | Ping response |

## Architecture

```text
Client ──WebSocket──► server.rs ──► SessionManager
                                         │
                                         ├── portable-pty (read/write/resize)
                                         └── broadcast channels per session
```

## Tests

```bash
cargo test -p relay-daemon
```

`tests/ws_smoke.rs` starts the server, creates a session running `echo relay-phase1`, and asserts streamed output.

## Security (Phase 1)

- Binds localhost only by default
- Dev token via `RELAY_DEV_TOKEN` — replace before LAN exposure
- Phase 5 adds Ed25519 QR pairing + TLS
