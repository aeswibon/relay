# APNs — push notifications

## Use cases (Phase 6)

| Event | Example |
|-------|---------|
| Tool approval | "Delete directory?" |
| Agent completed | "cargo test finished" |
| Agent stopped | "Claude session exited" |
| Deploy done | "Production deploy succeeded" |

## Architecture

```
Relay Daemon ──► APNs HTTP/2 API ──► Apple ──► iPhone
       │
       └── triggered by EventBus (approval.request, session.exited, ...)
```

Phone registers device token → sends to daemon on connect → stored in `relay.db` encrypted.

## APNs requirements

- Apple Developer account
- Push Notification capability on iOS app
- APNs auth key (.p8) or certificate on daemon side

**Decision:** Use **token-based auth** (.p8 key) — doesn't expire like certificates.

## Rust APNs client

Options: `a2` crate, or HTTP/2 via `reqwest` to `api.push.apple.com`.

Daemon sends:

```json
{
  "aps": {
    "alert": { "title": "Approval required", "body": "Delete src/tmp?" },
    "sound": "default",
    "category": "TOOL_APPROVAL"
  },
  "relay": { "approval_id": "...", "session_id": "..." }
}
```

## iOS handling

- Notification categories with **Approve / Reject** actions (UNNotificationCategory)
- Action triggers background URLSession to daemon (requires reachable daemon or queue)

**Limitation:** Phone can't reach `127.0.0.1` on Mac when away from home. Phase 6+ may need:

- Tailscale/relay tunnel, or
- Push carries enough context + queued approval on daemon until reconnect

Document as **Phase 6 constraint** — MVP notifications are informational; actionable approvals when on same network or via future tunnel.

## Relay implications

1. Defer APNs until v0.5
2. Design `NotificationManager` trait in Phase 1 event bus
3. Store APNs device tokens in SQLite with encryption key from macOS Keychain
4. iOS: request permission after pairing, not on first launch
5. Rich actions require daemon reachability strategy (follow-up research in Phase 6)
