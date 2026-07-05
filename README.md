<h1 align="center">Relay</h1>

<p align="center">
  <strong>Your AI agents, always within reach.</strong><br>
  Secure mobile control plane for AI agents running on your Mac.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="License"></a>
</p>

---

## Overview

Relay transforms your iPhone into the **developer control plane** for agents and sessions on your Mac — not another remote terminal app. Observe agent state, approve tool calls, review diffs, and continue work from anywhere.

| | |
|---|---|
| **Control plane** | Structured agent events, not just stdout |
| **Local-first** | Data stays on your devices — pairing, TLS, Ed25519 |
| **Ecosystem** | Integrates with Chronicle, Agent Brain, AgentForge, AgentOS |

### Ecosystem

```
Chronicle      → developer activity & observability
Agent Brain    → persistent memory
AgentForge     → agent runtime
AgentOS        → distributed orchestration
Relay          → mobile control plane
```

---

## Architecture

```text
Relay (iPhone)          SwiftUI native client
        │
        │  WebSocket / QUIC (later)
        ▼
Relay Daemon (Mac)      Session · PTY · Event bus · Git · Files · Auth
        │
        ▼
Claude Code · Codex · tmux · Docker · MCP · AgentForge · Chronicle
```

Deep dive: **[Documentation](docs/README.md)** · start with [Phase 0 research](docs/research/README.md)

---

## Repository layout

| Path | Purpose |
|------|---------|
| `crates/relay-core` | Domain types (sessions, IDs) |
| `crates/relay-protocol` | Wire protocol envelopes and messages |
| `crates/relay-daemon` | macOS background service (Phase 1+) |
| `apps/ios/Relay` | SwiftUI iPhone client (Phase 2+) |
| `docs/` | Architecture and research |

---

## Development status

| Phase | Status | Deliverable |
|-------|--------|-------------|
| **0 — Research** | ✅ Complete | Layer-by-layer research in `docs/research/` |
| **1 — Daemon** | ✅ Complete | PTY + WebSocket server on localhost |
| **2 — iPhone client** | ✅ Complete | SwiftUI sessions + terminal view |
| **3+** | Planned | See [roadmap](docs/03-roadmap.md) |

---

## Quick start (daemon)

```bash
# Build workspace
make build

# Start daemon (localhost:8765, token relay-dev)
make run

# Or with custom token
RELAY_DEV_TOKEN=secret ./scripts/dev-daemon.sh

# Health check
curl http://127.0.0.1:8765/health

# WebSocket (example with websocat)
websocat "ws://127.0.0.1:8765/ws?token=relay-dev"

# Run CI-equivalent checks
make verify
```

Data directory (planned): `~/.relay/`

---

## License

MIT — see [LICENSE](LICENSE).
