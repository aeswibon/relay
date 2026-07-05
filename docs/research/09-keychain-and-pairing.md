# Keychain and device pairing

## Threat model

| Threat | Mitigation |
|--------|------------|
| Random device connects | Ed25519 mutual auth |
| MITM on LAN | TLS 1.3 |
| Stolen phone | Biometric app lock + revocable device cert |
| Stolen Mac daemon | Paired device list revocable from phone |

## Identity model

Each device generates **Ed25519 keypair** on first launch:

- iPhone: Secure Enclave / Keychain (`kSecAttrAccessibleWhenUnlockedThisDeviceOnly`)
- Mac daemon: Keychain or file in `~/.relay/identity.pem` (0600)

Public keys exchanged during pairing; stored in `~/.relay/devices/<device_id>.json`.

## QR pairing flow (Phase 5)

```
Mac displays QR:
{
  "relay": "pair",
  "host": "192.168.1.10",
  "port": 8765,
  "nonce": "...",
  "daemon_pubkey": "base64..."
}

iPhone scans → signs nonce with device private key → POST /pair
Daemon verifies → adds device → returns session token + TLS cert pin
```

One-tap after scan. No passwords.

## Mutual authentication

On each WebSocket connect:

1. TLS handshake (daemon cert)
2. Client sends `Auth { device_id, signature, timestamp }`
3. Daemon verifies signature freshness (< 60s skew) and device allowlist
4. Returns `Hello` with capabilities

## Dev mode (Phase 1–4)

```bash
export RELAY_DEV_TOKEN=dev-secret
# Client: Authorization: Bearer dev-secret
# Bind 127.0.0.1 only
```

Remove dev token in production builds or require explicit `--insecure-dev`.

## iOS Keychain

Store:

- Device private key (non-exportable)
- Daemon host + pinned public key
- Session refresh token

Never store dev tokens in production Keychain entries.

## TLS

Use `rustls` in daemon with self-signed cert for LAN, or mkcert for dev. Production: cert per daemon install, pin SPKI in iOS app after pairing.

## Relay implications

1. Phase 1: `RELAY_DEV_TOKEN` + localhost only
2. Phase 5: implement full QR flow; remove default dev token
3. Crate `relay-auth` (future) for crypto primitives — `ed25519-dalek`, `rustls`
4. Audit log every pairing and approval in SQLite
5. Support device revocation from Mac and phone settings
