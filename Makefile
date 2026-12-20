.PHONY: help fmt fmt-check lint test build ci

help:
	@echo "targets: fmt fmt-check lint test build ci"

fmt:
	rustup run nightly cargo fmt --all

fmt-check:
	rustup run nightly cargo fmt --all --check

lint:
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace

build:
	cargo build --workspace

ci: fmt-check lint test
