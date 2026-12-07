#!/usr/bin/env python3
"""Launch the bundled synthetic personal snapshot. No real accounts or secrets."""
import os
from pathlib import Path
import shutil
import signal
import sys
import tempfile

from local_fixture import launch, on_terminate

ROOT = Path(__file__).resolve().parents[1]


def main():
    signal.signal(signal.SIGTERM, on_terminate)
    try:
        with tempfile.TemporaryDirectory(prefix="zpd-", dir="/tmp") as tmp:
            path = Path(tmp) / "snapshot.json"
            # TemporaryDirectory is private; create the file owner-only from the start.
            with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600),
                           "wb") as output:
                with (ROOT / "examples/personal-snapshot.synthetic.json").open("rb") as source:
                    shutil.copyfileobj(source, output)
            return launch(ROOT / "target/debug", path, "7", "8,9")
    except (OSError, RuntimeError) as exc:
        print(f"docker personal fixture: {exc}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        return 130


if __name__ == "__main__":
    sys.exit(main())
