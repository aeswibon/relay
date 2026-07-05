# SSH — comparison and non-goals

## What SSH provides

- Encrypted transport (TCP 22 or custom port)
- Remote shell via PTY
- Key-based authentication
- Port forwarding

## Why Relay is not SSH

| Concern | SSH | Relay |
|---------|-----|-------|
| Primary UX | Shell bytes | Agent state + approvals + git + files |
| Transport | SSH protocol | WebSocket (+ TLS), QUIC later |
| Pairing | Host keys + `known_hosts` | QR + Ed25519 device identities |
| Session semantics | Shell | Named sessions, agent events, tmux |
| Ecosystem | None | Chronicle, Agent Brain, AgentForge |

Relay **may run SSH inside a PTY** (user runs `ssh` in a Relay session) but Relay itself is not an SSH server.

## When SSH patterns apply

- **Host verification** → Ed25519 device pinning (Phase 5)
- **Keepalive** → WebSocket ping/pong + TCP keepalive
- **Multiplexing** → One WebSocket, multiple logical sessions via `session_id`

## mosh / EternalTerminal

UDP-based roaming terminals. Interesting for mobile networks but:

- Requires mosh server on Mac
- Doesn't solve agent semantics or approvals

QUIC (Phase 15+) addresses roaming at Relay layer if needed.

## Relay implications

1. Do not implement SSH protocol in Relay daemon
2. Bind to LAN only after mutual TLS + pairing (Phase 5)
3. Borrow UX patterns from SSH apps (session list, reconnect) not wire protocol
4. Document for users: "Relay complements SSH; it doesn't replace your SSH keys"
