# Relay documentation

Guides for understanding, building, and extending Relay.

## Reading order

| # | Document | Summary |
|---|----------|---------|
| 0 | [Phase 0 research](./research/README.md) | PTY, terminals, transport, iOS, security — read before coding |
| 1 | [Introduction](./01-introduction.md) | Problem, audience, positioning |
| 2 | [System design](./02-system-design.md) | Daemon, client, protocol, event bus |
| 3 | [Roadmap](./03-roadmap.md) | Phased delivery through v2.0 |
| 4 | [Phase 1 daemon](./04-phase-1-daemon.md) | Run, protocol, tests |
| 5 | [Phase 2 iOS client](./05-phase-2-ios.md) | Build and run the iPhone app |

**New here?** Complete **Phase 0 research**, then read **1 → 2 → 4** to run the daemon.

## Architecture at a glance

```mermaid
flowchart TB
  subgraph phone["Relay (iPhone)"]
    UI[SwiftUI client]
  end

  subgraph mac["Relay Daemon (Mac)"]
    API[WebSocket API]
    SM[Session Manager]
    PTY[PTY Manager]
    EB[Event Bus]
  end

  subgraph agents["Agents & tools"]
    CC[Claude Code]
    TM[tmux]
    CH[Chronicle]
  end

  UI <-->|JSON envelopes| API
  API --> SM --> PTY
  SM --> EB
  EB --> CH
  PTY --> CC
  PTY --> TM
```

## Related projects

- [Chronicle](../) — local developer observability (sibling repo)
- Agent Brain — persistent agent memory
- AgentForge — agent runtime
- AgentOS — distributed orchestration
