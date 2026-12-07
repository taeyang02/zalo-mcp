#!/usr/bin/env python3
"""Launch the read-only synthetic Zalo MCP over STDIO, with private temporary state."""
import argparse
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time


def fixture_env(root):
    # Do not pass existing Zalo/OAuth credentials to either process.
    env = {"PATH": os.defpath, "LANG": "C"}
    key_dir = root / "keys"
    cache_dir = root / "cache"
    key_dir.mkdir(mode=0o700)
    cache_dir.mkdir(mode=0o700)
    key = key_dir / "cache.key"
    with os.fdopen(os.open(key, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600),
                   "wb") as handle:
        handle.write(os.urandom(32))
    env.update(ZALO_SOCKET=str(root / "core.sock"),
               ZALO_CLIENT_UID=str(os.getuid()), ZALO_DAEMON_UID=str(os.getuid()),
               ZALO_ACCOUNT_ID="7", ZALO_ALLOWED_IDS="8",
               ZALO_CACHE_DIR=str(cache_dir), ZALO_CACHE_KEY_FILE=str(key))
    return env


def stop(process):
    if process is not None and process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=3)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=3)


def launch(bin_dir):
    daemon_path = bin_dir / "zalo-daemon"
    gateway_path = bin_dir / "zalo-mcp"
    for path in (daemon_path, gateway_path):
        if not path.is_file() or not os.access(path, os.X_OK):
            raise RuntimeError("missing compiled binaries; build with the CI lockfile first")
    # macOS Unix sockets have a small pathname limit; keep the base short.
    with tempfile.TemporaryDirectory(prefix="zmp-", dir="/tmp") as tmp:
        root = Path(tmp)
        env = fixture_env(root)
        daemon = gateway = None
        try:
            daemon = subprocess.Popen([str(daemon_path), "--fixture"], env=env,
                                      stdin=subprocess.DEVNULL, stdout=sys.stderr)
            deadline = time.monotonic() + 10
            while not (root / "core.sock").exists():
                if daemon.poll() is not None or time.monotonic() >= deadline:
                    raise RuntimeError("fixture daemon did not become ready")
                time.sleep(0.05)
            gateway_env = dict(env)
            for name in ("ZALO_CACHE_DIR", "ZALO_CACHE_KEY_FILE", "ZALO_CLIENT_UID"):
                gateway_env.pop(name)
            # Only gateway stdout is MCP protocol; supervisor diagnostics go to stderr.
            gateway = subprocess.Popen([str(gateway_path), "--gateway"], env=gateway_env)
            while gateway.poll() is None:
                if daemon.poll() is not None:
                    raise RuntimeError("fixture daemon stopped")
                time.sleep(0.05)
            return gateway.returncode
        finally:
            stop(gateway)
            stop(daemon)


def on_terminate(_signum, _frame):
    raise SystemExit(143)


def main():
    signal.signal(signal.SIGTERM, on_terminate)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path,
                        default=Path(__file__).resolve().parents[1] / "target/debug")
    args = parser.parse_args()
    try:
        return launch(args.bin_dir.resolve())
    except (OSError, RuntimeError) as exc:
        print(f"local fixture: {exc}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        return 130


if __name__ == "__main__":
    sys.exit(main())
