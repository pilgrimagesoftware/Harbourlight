.PHONY: all help fmt fmt-check size-check declared-check pins-check lint test build run-shell run-gen ci print-rustfmt-nightly

# Default: the whole gate, in the order CI runs it.
default: ci

NAME ?= Harbourlight
URL ?= https://example.com/
PROFILE_ID ?= 00000000-0000-4000-8000-000000000001

# The largest a Rust source file may get before it has to be split.
RUST_FILE_LINE_LIMIT ?= 500

# Single source of truth for the rustfmt toolchain. rustfmt.toml enables
# unstable options, so formatting is reproducible only on one exact nightly.
# CI installs whatever this names via print-rustfmt-nightly.
RUSTFMT_NIGHTLY ?= nightly-2026-09-21

print-rustfmt-nightly:
	@echo $(RUSTFMT_NIGHTLY)

help:
	@echo "targets: fmt fmt-check size-check declared-check pins-check lint test build run-shell run-gen ci"

fmt:
	# Run twice because rustfmt is not idempotent in one pass under indent_style = "Visual".
	# Pass RUSTFMT explicitly so a non-rustup binary on PATH cannot shadow the pinned nightly.
	RUSTFMT="$$(rustup which --toolchain $(RUSTFMT_NIGHTLY) rustfmt)" rustup run $(RUSTFMT_NIGHTLY) cargo fmt --all
	RUSTFMT="$$(rustup which --toolchain $(RUSTFMT_NIGHTLY) rustfmt)" rustup run $(RUSTFMT_NIGHTLY) cargo fmt --all

fmt-check:
	RUSTFMT="$$(rustup which --toolchain $(RUSTFMT_NIGHTLY) rustfmt)" rustup run $(RUSTFMT_NIGHTLY) cargo fmt --all --check

size-check:
	@./scripts/check-file-size.sh $(RUST_FILE_LINE_LIMIT)

declared-check:
	@./scripts/check-declared-modules.sh

pins-check:
	@./scripts/check-action-pins.sh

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

all: ci

ci: fmt-check size-check declared-check pins-check lint test build
