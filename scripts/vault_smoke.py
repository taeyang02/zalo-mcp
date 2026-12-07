"""Operator-only vault import/clear test with synthetic credentials."""
import os
import subprocess
import tempfile
from pathlib import Path

BIN = Path(__file__).resolve().parents[1] / "target/debug/zalo-vault"

with tempfile.TemporaryDirectory(prefix="zalo-vault-") as tmp:
    root = Path(tmp)
    vault = root / "vault"
    keys = root / "keys"
    vault.mkdir(mode=0o700)
    keys.mkdir(mode=0o700)
    key = keys / "vault.key"
    token = root / "token"
    key.write_bytes(os.urandom(32))
    token.write_text("synthetic-token-only-8125", encoding="utf-8")
    for path in (key, token):
        path.chmod(0o600)
    env = dict(os.environ, ZALO_VAULT_DIR=str(vault), ZALO_VAULT_KEY_FILE=str(key),
               ZALO_ACCOUNT_ID="7", ZALO_OA_TOKEN_FILE=str(token))
    result = subprocess.run([str(BIN), "import"], env=env, capture_output=True, check=True)
    assert b"synthetic-token-only-8125" not in result.stdout + result.stderr
    db = vault / "vault.db"
    assert not db.read_bytes().startswith(b"SQLite format 3")
    assert b"synthetic-token-only-8125" not in db.read_bytes()
    result = subprocess.run([str(BIN), "export"], env=env, capture_output=True)
    assert result.returncode != 0
    assert b"synthetic-token-only-8125" not in result.stdout + result.stderr
    subprocess.run([str(BIN), "clear"], env=env, capture_output=True, check=True)
    print("Operator vault smoke: PASS")
