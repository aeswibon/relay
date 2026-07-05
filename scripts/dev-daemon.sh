#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export RELAY_DEV_TOKEN="${RELAY_DEV_TOKEN:-relay-dev}"
export RUST_LOG="${RUST_LOG:-relay_daemon=info}"
exec cargo run -p relay-daemon -- start "$@"
