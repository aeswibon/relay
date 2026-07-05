# Development roadmap

Phased delivery from terminal streaming to fleet control.

| Version | Phase | Goal |
|---------|-------|------|
| v0.1 | 1–2 | Live terminal streaming |
| v0.2 | 3 | Interactive terminal (resize, colors, ctrl) |
| v0.3 | 4 | Persistent sessions (tmux) |
| v0.4 | 5 | Secure QR pairing |
| v0.5 | 6 | Push notifications (APNs) |
| v0.6 | 7 | Agent-aware event model |
| v0.7 | 8 | Tool approval workflows |
| v0.8 | 9 | Git integration |
| v0.9 | 10 | File explorer |
| v1.0 | 11 | Multi-agent support |
| v1.1 | 12 | Chronicle integration |
| v1.2 | 13 | Agent Brain integration |
| v2.0 | 14–15 | AgentOS fleet + Plugin SDK |

## Current status

- **Phase 0** ✅ — Research complete (`docs/research/`)
- **Phase 1** ✅ — `relay-daemon`: PTY + WebSocket on `127.0.0.1:8765`
- **Phase 2** ✅ — SwiftUI iPhone client (`apps/ios/`)
- **Phase 3** 🔜 — Interactive terminal (SwiftTerm, resize, ctrl keys)

## Phase 1 deliverables (done)

- `SessionManager` spawns shell PTY via `portable-pty`
- Axum WebSocket server at `/ws` with dev token auth
- JSON envelope protocol: create/list/attach sessions, terminal I/O, resize
- Integration test: create session + stream `echo` output

## Phase 2 next steps

1. Create Xcode project under `apps/ios/Relay`
2. Implement `RelayClient` with `URLSessionWebSocketTask`
3. Sessions list + raw terminal output view
