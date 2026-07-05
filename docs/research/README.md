# Phase 0 — Research

> **Objective:** Understand every layer before writing code.

Read these in order. Each document ends with **Relay implications** — concrete decisions for implementation.

| # | Topic | Document |
|---|-------|----------|
| 1 | PTYs and terminal I/O | [01-pty-and-terminals.md](./01-pty-and-terminals.md) |
| 2 | Escape sequences & emulation | [02-escape-sequences.md](./02-escape-sequences.md) |
| 3 | tmux and persistent sessions | [03-tmux-and-sessions.md](./03-tmux-and-sessions.md) |
| 4 | SSH (comparison) | [04-ssh-comparison.md](./04-ssh-comparison.md) |
| 5 | WebSockets and QUIC | [05-transport.md](./05-transport.md) |
| 6 | SwiftUI networking | [06-ios-client.md](./06-ios-client.md) |
| 7 | macOS security & launchd | [07-macos-daemon.md](./07-macos-daemon.md) |
| 8 | APNs push notifications | [08-apns.md](./08-apns.md) |
| 9 | Keychain & device pairing | [09-keychain-and-pairing.md](./09-keychain-and-pairing.md) |

## Exit criteria (Phase 0 complete)

- [x] Document PTY lifecycle and Rust crate choice (`portable-pty`)
- [x] Document escape sequence handling strategy for iOS terminal view
- [x] Document tmux attach/detach model for Phase 4
- [x] Document why Relay ≠ SSH
- [x] Document WebSocket framing and future QUIC path
- [x] Document iOS WebSocket + Keychain patterns
- [x] Document launchd daemon installation model
- [x] Document APNs architecture for Phase 6
- [x] Document Ed25519 QR pairing flow for Phase 5
- [x] Scaffold monorepo with protocol types aligned to research

**Next:** [Phase 2 — iPhone client](../../apps/ios/Relay/) — SwiftUI + WebSocket client.
