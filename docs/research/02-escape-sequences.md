# Escape sequences and terminal emulation

## Why this matters

PTY output includes **ANSI/VT escape sequences** — not plain text. A phone terminal view must either:

1. **Parse and render** escapes (full terminal emulator), or
2. **Strip/simplify** for v0.1 read-only preview

Relay Phase 3 requires option 1 for interactive use.

## Common sequences

| Sequence | Meaning |
|----------|---------|
| `\x1b[31m` | Red foreground (SGR) |
| `\x1b[2J` | Clear entire screen |
| `\x1b[H` | Cursor home |
| `\x1b[?25h` | Show cursor |
| `\x1b[?25l` | Hide cursor |
| `\x1b]0;title\x07` | Set window title (OSC) |
| `\r\n` | Carriage return + line feed |

Modern CLIs (Claude Code, Codex) assume **256-color** or **truecolor** (`\x1b[38;2;r;g;bm`).

## Emulator architecture

Standard model (used by xterm, iTerm2, SwiftTerm):

```
bytes → Parser (state machine) → Screen buffer (grid of cells)
                                      ↓
                                 Render layer (SwiftUI / Metal)
```

Each cell: `{ char, fg, bg, bold, underline, ... }`

## iOS options

| Library | Notes |
|---------|-------|
| [SwiftTerm](https://github.com/migueldeicaza/SwiftTerm) | Pure Swift VT100/xterm subset, SwiftUI/UIKit |
| Custom parser | High effort, not recommended |

**Decision:** Evaluate **SwiftTerm** in Phase 2 spike. It handles most CLI tool output including colors and cursor movement.

## Daemon-side processing

The daemon should **not** strip escapes (loses information). Optional future plugin: `strip_ansi` for notification previews only.

Agent structured events (Phase 7) bypass the terminal stream entirely.

## Unicode and width

Terminal emulators must handle:

- UTF-8 multibyte characters
- East Asian wide characters (width 2)
- Combining characters

SwiftTerm handles most of this; test with `htop`, `vim`, Claude Code TUI.

## Relay implications

1. v0.1–v0.2: Can show raw text with visible escape garbage — acceptable for internal testing only
2. v0.3: Integrate SwiftTerm (or equivalent) on iOS before calling terminal "interactive"
3. Daemon forwards raw PTY bytes unchanged
4. Parse OSC title sequences optionally to update session name in UI
5. Phase 7 agent dashboard does not depend on ANSI parsing — uses structured `AgentStatus` messages
