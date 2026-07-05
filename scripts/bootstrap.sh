#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --workspace
cargo test --workspace
echo "Relay workspace ready."
