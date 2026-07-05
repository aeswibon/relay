# iOS client — SwiftUI and networking

## App architecture (Phase 2)

```
RelayApp
├── Models/          Session, ConnectionState (Observation @Observable)
├── Services/
│   ├── RelayClient  WebSocket + decode Envelope
│   └── KeychainService
└── Views/
    ├── SessionsListView
    ├── TerminalView   (SwiftTerm wrapper, Phase 3)
    └── SettingsView
```

## State management

Use **Observation** (`@Observable` macro, iOS 17+):

```swift
@Observable
final class RelayConnection {
    var state: ConnectionState = .disconnected
    var sessions: [SessionSummary] = []
}
```

Avoid heavy Redux-like patterns — few screens, server is source of truth.

## WebSocket: URLSessionWebSocketTask

```swift
let task = URLSession.shared.webSocketTask(with: url)
task.resume()
task.send(.string(json)) { ... }
task.receive { result in ... }  // loop receive
```

Consider dedicated `URLSession` with `waitsForConnectivity = true` for auto-reconnect.

## Codable parity with Rust

Generate or hand-maintain Swift structs matching `relay-protocol` tagged enums. Options:

| Approach | Tradeoff |
|----------|----------|
| Hand-written Swift | Drift risk |
| JSON Schema → swift | CI check |
| Shared proto (not chosen) | Heavier toolchain |

**Decision:** Hand-written Swift in Phase 2 with CI golden JSON fixtures from Rust tests.

## Terminal view

Phase 2: `Text(AttributedString)` or scrollable raw text — dev only.

Phase 3: `SwiftTerm` embedded in `UIViewRepresentable`.

## Keyboard

- Custom accessory bar: Ctrl, Esc, Tab, arrows
- `UIKeyCommand` for hardware keyboard (iPad)
- Send bytes as `TerminalInput.data` (UTF-8 string; special keys as control chars)

## Background execution

iOS suspends apps — **sessions keep running on Mac**, not on phone. On foreground:

1. Reconnect WebSocket
2. `AttachSession`
3. Refresh terminal snapshot

Use **BGAppRefreshTask** sparingly; push notifications (Phase 6) for important events.

## Relay implications

1. Minimum target: iOS 17 (Observation)
2. `RelayClient` actor for thread-safe WebSocket
3. Settings: host, port, dev token (Keychain)
4. No Xcode project in repo yet — create in Phase 2; `apps/ios/Relay/README.md` documents setup
5. Dark mode default — matches developer tooling aesthetic
