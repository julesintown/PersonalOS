# PersonalOS Milestone-0 developer commands (briefing §47).
# No root required. Requires: Rust, Node/pnpm.

set shell := ["bash", "-uc"]

# List available commands.
default:
    @just --list

# Install JS deps for the shell.
setup:
    cd apps/shell && pnpm install

# Run core (:8787) and shell (:5173) together for development.
dev:
    #!/usr/bin/env bash
    set -euo pipefail
    echo "starting personalos-core on :8787 and shell on :5173"
    ( POS_DATA_DIR=${POS_DATA_DIR:-./data} cargo run -p pos-core ) &
    CORE=$!
    trap "kill $CORE 2>/dev/null || true" EXIT
    cd apps/shell && pnpm dev

# Run only the Rust core daemon.
core:
    POS_DATA_DIR=${POS_DATA_DIR:-./data} cargo run -p pos-core

# Run only the shell dev server (expects core already running).
shell:
    cd apps/shell && pnpm dev

# Run the full test suite (Rust unit + capability-denial + storage + provider).
test:
    cargo test
    cd apps/shell && pnpm build

# Type-check + production build of the shell.
build:
    cargo build --release
    cd apps/shell && pnpm build

# Export the machine-readable experiment report (core must be running).
export-experiment out="docs/research/milestone-0-results.json":
    curl -s http://127.0.0.1:8787/v1/experiment/export | tee {{out}}
    @echo ""
    @echo "wrote {{out}}"

# Format Rust code.
fmt:
    cargo fmt

# Remove build artifacts and local data (keeps migrations/schemas).
clean:
    cargo clean
    rm -rf apps/shell/dist apps/shell/node_modules
