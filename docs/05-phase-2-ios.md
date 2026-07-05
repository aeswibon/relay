# Phase 2 — iPhone Client

Native SwiftUI app connecting to `relay-daemon` over WebSocket.

## Features

- Sessions list with live refresh
- Terminal view (monospaced text, ANSI stripped)
- Command input field
- Settings stored in Keychain (host, port, dev token)
- Auto-connect on launch

## Build

```bash
cd apps/ios
xcodegen generate
open Relay.xcodeproj
```

Select iPhone Simulator → Run.

## Architecture

```
RelayApp
├── RelayConnection (@Observable)
├── RelayClient (URLSessionWebSocketTask)
├── SessionsListView
├── TerminalView
└── SettingsView
```

## Phase 3 next

- SwiftTerm for full ANSI/cursor support
- Keyboard accessory (Ctrl, Esc, arrows)
- Resize PTY on orientation change
