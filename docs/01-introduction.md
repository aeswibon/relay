# Introduction

## Problem

Developers run AI agents on their Mac — Claude Code, Codex, Aider, custom MCP workflows — but have no good way to **observe, intervene, or continue** that work from a phone. Existing SSH/terminal apps show raw bytes. They don't understand agent state, tool approvals, or structured progress.

## Solution

Relay is the **mobile control plane**: a native iPhone app paired with a Mac daemon that understands both terminal I/O and structured agent events.

## Audience

- Developers who run long-lived agent sessions on a Mac
- Teams building on the Chronicle / Agent Brain / AgentForge stack
- Anyone who needs human-in-the-loop approvals away from their desk

## Principles

1. **State over streams** — Prefer structured events (`running_tool`, `waiting_approval`) over parsing ANSI output.
2. **Local-first** — No cloud account required. Pair devices directly; data stays on your hardware.
3. **Protocol-first** — Wire format designed in Phase 0 so v0.1 terminal streaming doesn't block v0.6 agent awareness.
4. **Ecosystem-native** — Chronicle for timelines, Agent Brain for memory, AgentForge for execution — Relay is the remote surface.

## Non-goals (for now)

- Replacing a full IDE or git client on phone
- Cloud-hosted relay servers
- Windows/Linux daemon (future)
