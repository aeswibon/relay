.PHONY: verify fmt test clippy build daemon run

verify: fmt test clippy

fmt:
	cargo fmt --all -- --check

test:
	cargo test --workspace

clippy:
	cargo clippy --workspace -- -D warnings

build:
	cargo build --workspace

daemon:
	cargo run -p relay-daemon -- --help

run:
	RELAY_DEV_TOKEN=relay-dev cargo run -p relay-daemon -- start
