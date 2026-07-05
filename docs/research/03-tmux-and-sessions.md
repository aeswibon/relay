# tmux and persistent sessions

## Problem

If Relay disconnects or the phone sleeps, a bare PTY child may receive `SIGHUP` and die. Developers expect sessions to **survive** disconnects — like SSH + tmux.

## tmux model

```
relay-daemon spawns: tmux new-session -s relay-abc
                           │
                           └── window runs claude / zsh / etc.
```

- **Session** persists in tmux server until killed
- Client **attaches** and **detaches** without stopping work
- Output scrollback buffered server-side

## Integration strategies

| Strategy | Description | Phase |
|----------|-------------|-------|
| A. User-managed tmux | User starts tmux manually; Relay PTY attaches to `tmux attach` | 4 |
| B. Daemon-managed tmux | Relay always wraps sessions in tmux | 4+ |
| C. Native persistence | Daemon keeps PTY alive without tmux | 4 fallback |

**Decision:** Support **A first** (attach to existing tmux), then **B** as opt-in default for agent sessions.

## tmux control mode

`tmux -CC` (control mode) speaks a line protocol for pane management — overkill for v0.3. Prefer simple `tmux attach -t name` in a PTY.

## Commands

```bash
# List sessions (from daemon helper)
tmux list-sessions -F '#{session_name}'

# Attach (inside Relay PTY)
tmux attach-session -t relay-abc

# New named session
tmux new-session -d -s relay-abc -c /path/to/repo
```

## Scrollback

tmux history exceeds phone screen. Options:

- Stream live pane only (Phase 3)
- `tmux capture-pane -p -S -5000` on attach for history snapshot (Phase 4)

## Relay implications

1. Phase 4: `SessionKind::Tmux` with `tmux_session_name` metadata
2. Detach = close WebSocket, keep tmux session running
3. Reconnect = new PTY running `tmux attach -t <name>`
4. Search/naming maps to tmux session names
5. Don't embed tmux in Phase 1 — prove bare PTY first
