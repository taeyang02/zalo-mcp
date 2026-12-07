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
python3 scripts/ipc_smoke.py
python3 scripts/test_local_fixture.py
python3 scripts/personal_smoke.py
python3 scripts/vault_smoke.py
python3 scripts/oauth_preflight.py --self-test
output_file="$(mktemp)"
trap 'rm -f "$output_file"' EXIT
if ZALO_OA_ALLOWED_USER_IDS=123 target/debug/zalo-oa history 456 0 1 >"$output_file" 2>&1; then
  echo "unexpected authorization success" >&2
  exit 1
fi
grep -Fxq 'zalo-oa: conversation denied' "$output_file" || { echo "ACL denial reason mismatch" >&2; exit 1; }
echo "OA unauthorized history: PASS"
