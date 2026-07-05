# Relay iOS

SwiftUI client — Phase 2.

## Setup

```bash
cd apps/ios
xcodegen generate   # if Relay.xcodeproj missing
open Relay.xcodeproj
```

Run on **iPhone Simulator** with daemon on Mac:

1. `make run` in repo root
2. Settings → host `127.0.0.1`, port `8765`, token `relay-dev`
3. Sessions → New → tap session → send commands

Physical device: use your Mac's LAN IP instead of `127.0.0.1`.
