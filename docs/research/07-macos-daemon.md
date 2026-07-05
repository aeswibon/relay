# macOS daemon — security and launchd

## Daemon responsibilities

- Long-running background process
- Owns PTY sessions and WebSocket listener
- Reads/writes `~/.relay/`

## launchd integration

Follow Chronicle pattern:

```xml
<!-- ~/Library/LaunchAgents/com.relay.daemon.plist -->
<key>Label</key><string>com.relay.daemon</string>
<key>ProgramArguments</key>
<array>
  <string>/usr/local/bin/relay-daemon</string>
  <string>start</string>
</array>
<key>RunAtLoad</key><true/>
<key>KeepAlive</key><true/>
```

CLI subcommands (planned):

```bash
relay-daemon install    # write plist, load
relay-daemon uninstall
relay-daemon start      # foreground dev
relay-daemon status
```

## Code signing

- Developer ID signed binary for distribution
- Hardened runtime
- Notarization for public release (post v0.4)

Local dev: unsigned `cargo run` is fine.

## Network exposure

| Phase | Bind address |
|-------|--------------|
| 1–3 | `127.0.0.1` only |
| 5+ | User opt-in `0.0.0.0` with TLS + pairing |

Never expose unauthenticated PTY to LAN.

## macOS permissions

Relay daemon likely needs:

- **None** for basic PTY + localhost WebSocket
- **Full Disk Access** — only if file explorer crosses protected dirs (Phase 10, user prompt)
- **Notifications** — for local macOS alerts optional; APNs is phone-side

No Accessibility API required (unlike some terminal recorders).

## Sandboxing

Don't sandbox the daemon — it must spawn shells. Sign and notarize instead.

## Data directory

```
~/.relay/
├── config.toml
├── relay.db
├── devices/
└── logs/relay.log
```

Permissions: `0700` on directory.

## Relay implications

1. Phase 1: foreground `relay-daemon start` only
2. Phase 1.5: launchd plist + `install` subcommand
3. Log via `tracing` to file + stderr
4. Single-instance lock (pid file or flock) like Chronicle daemon
5. Integrate with Homebrew cask later (post v0.4)
