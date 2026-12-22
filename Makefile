.PHONY: help fmt fmt-check lint test build run ci

NAME ?= Harbourlight
URL ?= https://example.com/
PROFILE_ID ?= 00000000-0000-4000-8000-000000000001

help:
	@echo "targets: fmt fmt-check lint test build run ci"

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

run-shell:
	cargo build -p harbourlight-shell
	@printf '{\n  "name": "%s",\n  "url": "%s",\n  "profile_id": "%s"\n}\n' "$(NAME)" "$(URL)" "$(PROFILE_ID)" > target/debug/harbourlight.json
	./target/debug/harbourlight-shell

run-gen:
	cargo build -p harbourlight-gen
	@printf '{\n  "name": "%s",\n  "url": "%s",\n  "profile_id": "%s"\n}\n' "$(NAME)" "$(URL)" "$(PROFILE_ID)" > target/debug/harbourlight.json
	./target/debug/harbourlight-gen

ci: fmt-check lint test
