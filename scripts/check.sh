#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cargo >/dev/null || { echo "BLOCKED: cargo is not installed" >&2; exit 1; }
cargo fmt --all -- --check
test -f Cargo.lock || { echo "BLOCKED: generate and review Cargo.lock first" >&2; exit 1; }
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --locked
python3 scripts/smoke.py
