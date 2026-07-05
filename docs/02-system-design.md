# System design

## Processes

| Process | Platform | Role |
|---------|----------|------|
| `relay-daemon` | macOS | PTY sessions, WebSocket API, event bus, git/files |
| `Relay.app` | iOS | Native UI: sessions, terminal, approvals, diffs |

## Crates

| Crate | Responsibility |
|-------|----------------|
| `relay-core` | `SessionId`, `SessionSummary`, shared enums |
| `relay-protocol` | JSON envelope + tagged client/daemon messages |
| `relay-daemon` | Binary entrypoint, services (Phase 1+) |

Future crates (not yet scaffolded):

| Crate | Phase | Responsibility |
|-------|-------|----------------|
| `relay-store` | 4 | SQLite session history |
| `relay-auth` | 5 | Ed25519 device identities |
| `relay-git` | 9 | libgit2 wrappers |
| `relay-notify` | 6 | APNs bridge |

## Wire protocol

All messages use an envelope:

```json
{
  "v": 1,
  "seq": 42,
  "ts": 1710000000000,
  "msg": { "type": "terminal_output", "session_id": "...", "data": "..." }
}
```

Client → daemon and daemon → client both use tagged JSON (`type` field). See `crates/relay-protocol/src/messages.rs`.

**Why JSON in v0.1?** Debuggability and Swift `Codable` parity. Binary frames (CBOR/MessagePack) can layer inside WebSocket later without changing semantics.

## Event bus (daemon internal)

```
PTY output ──┐
Git hook  ───┼──► EventBus ──► WebSocket fanout
Chronicle ───┤              └──► SQLite persistence
Agent hook ──┘
```

Subscribers register by event type. Phase 7 adds structured `AgentStatus` events without changing the bus shape.

## Storage

Planned layout under `~/.relay/`:

```
~/.relay/
├── relay.db          # sessions, devices, audit log
├── devices/          # paired device public keys
├── config.toml
└── logs/
```

## Security model (summary)

| Phase | Mechanism |
|-------|-----------|
| 0–3 | Localhost bind + dev token |
| 5 | Ed25519 mutual auth, QR pairing, TLS |
| 6+ | APNs device tokens stored encrypted |

See [research/08-keychain-and-pairing.md](./research/08-keychain-and-pairing.md).

## Chronicle integration (Phase 12)

Relay daemon subscribes to Chronicle's Unix socket IPC (length-prefixed JSON) — same pattern as `chronicle-mcp`. No duplicate collectors.

## Comparison to SSH

Relay is **not** SSH. SSH gives you a shell; Relay gives you session management, agent semantics, and ecosystem hooks. SSH may still run *inside* a Relay PTY session.
