"""Launcher-only tests. The fake executables are NOT the Rust application."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

LAUNCHER = Path(__file__).with_name("local_fixture.py")
DAEMON = '''#!/usr/bin/env python3
import os, socket, sys
from pathlib import Path
assert sys.argv[1:] == ["--fixture"]
assert "ZALO_OA_TOKEN_FILE" not in os.environ
assert "TEST_SECRET" not in os.environ
key = Path(os.environ["ZALO_CACHE_KEY_FILE"])
assert key.stat().st_mode & 0o777 == 0o600
assert key.stat().st_size == 32
sock = socket.socket(socket.AF_UNIX)
sock.bind(os.environ["ZALO_SOCKET"])
sock.listen(1)
print("fixture stub started", flush=True)
while True:
    conn, _ = sock.accept()
    conn.close()
'''
GATEWAY = '''#!/usr/bin/env python3
import os, socket, sys
assert sys.argv[1:] == ["--gateway"]
assert "ZALO_CACHE_KEY_FILE" not in os.environ
assert "ZALO_OA_TOKEN_FILE" not in os.environ
assert "TEST_SECRET" not in os.environ
sock = socket.socket(socket.AF_UNIX)
sock.connect(os.environ["ZALO_SOCKET"])
sock.close()
print(sys.stdin.readline().strip(), flush=True)
'''


class LocalFixtureTest(unittest.TestCase):
    def test_fixture_processes_and_clean_stdout(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name, source in (("zalo-daemon", DAEMON), ("zalo-mcp", GATEWAY)):
                exe = root / name
                exe.write_text(source, encoding="utf-8")
                exe.chmod(0o700)
            result = subprocess.run(
                [sys.executable, str(LAUNCHER), "--bin-dir", tmp],
                input='{"jsonrpc":"2.0","id":1}\n', text=True,
                capture_output=True, timeout=15,
                env=dict(os.environ, ZALO_OA_TOKEN_FILE="invalid", TEST_SECRET="stub"),
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout, '{"jsonrpc":"2.0","id":1}\n')
            self.assertIn("fixture stub started", result.stderr)

    def test_missing_binary_fails_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            result = subprocess.run(
                [sys.executable, str(LAUNCHER), "--bin-dir", tmp],
                capture_output=True, text=True, timeout=5,
            )
            self.assertEqual(result.returncode, 1)
            self.assertEqual(result.stdout, "")
            self.assertIn("missing compiled binaries", result.stderr)


if __name__ == "__main__":
    unittest.main()
