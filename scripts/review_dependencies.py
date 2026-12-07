#!/usr/bin/env python3
"""Check exact CI dependency evidence and produce a conservative triage report.
Python 3.11+. Metadata screening is not license clearance or an SBOM.
"""
import argparse
import collections
import hashlib
import json
import sys
import tomllib
import zipfile
from pathlib import Path

ARCHIVE_SHA = "ee6ce958b7db2995411ef066cd412cd685b5a4368f332a22545a7f5d6e70ee64"
LOCK_SHA = "60c6d4ea10d6ecc18eac0d7377644d74830bc6c16a861b7ab22916d8c50a4b6d"
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
# Only exact expressions whose alternatives/conjunctions have a simple
# permissive choice. Other expressions require review; no substring matching.
CANDIDATES = {
    "MIT", "Apache-2.0", "BSD-3-Clause", "ISC",
    "MIT OR Apache-2.0", "Apache-2.0 OR MIT",
    "MIT/Apache-2.0", "Apache-2.0/MIT",
    "Unlicense OR MIT", "Unlicense/MIT",
    "Apache-2.0 OR ISC OR MIT",
    "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT",
    "CC0-1.0 OR MIT-0 OR Apache-2.0",
    "MIT OR Apache-2.0 OR Zlib", "Zlib OR Apache-2.0 OR MIT",
    "MIT AND BSD-3-Clause", "Apache-2.0 AND ISC",
    "Apache-2.0 OR BSL-1.0", "ISC AND (Apache-2.0 OR ISC)",
    "MIT OR Apache-2.0 OR LGPL-2.1-or-later",
}

def digest(data):
    return hashlib.sha256(data).hexdigest()

def identity(package):
    return package["name"], package["version"], package["source"]

def inspect(archive):
    data = archive.read_bytes()
    if digest(data) != ARCHIVE_SHA:
        raise ValueError("unexpected CI artifact SHA-256")
    with zipfile.ZipFile(archive) as z:
        lock_data = z.read("Cargo.lock")
        inventory_data = z.read("artifacts/dependency-inventory.json")
    if digest(lock_data) != LOCK_SHA:
        raise ValueError("unexpected Cargo.lock SHA-256")
    lock = tomllib.loads(lock_data.decode("utf-8"))
    inventory = json.loads(inventory_data)
    external = [p for p in lock["package"] if "source" in p]
    packages = inventory["packages"]
    expected = {identity(p) for p in external}
    actual = {identity(p) for p in packages}
    if (expected != actual or len(expected) != len(external)
            or len(actual) != len(packages) or len(actual) != 230):
        raise ValueError("lock/inventory package mismatch")
    for p in external:
        checksum = p.get("checksum", "")
        if (p["source"] != REGISTRY or len(checksum) != 64
                or any(c not in "0123456789abcdef" for c in checksum)):
            raise ValueError("unapproved source or invalid checksum")
    manual = []
    for p in packages:
        if p.get("license") not in CANDIDATES:
            manual.append({k: p.get(k) for k in ("name", "version", "license")})
    return {
        "status": "REVIEW_REQUIRED",
        "ci_run": 47788834760,
        "commit": "7304bcb5a4eb58d6410356775cee656c909ed690",
        "archive_sha256": ARCHIVE_SHA,
        "lock_sha256": LOCK_SHA,
        "external_packages": len(packages),
        "license_counts": dict(collections.Counter(p.get("license") for p in packages)),
        "manual_expression_review": manual,
        "candidate_count": len(packages) - len(manual),
        "release_allowed": False,
        "remaining": [
            "review source license files and select permitted alternatives for every package",
            "approve scoped exceptions and native/build dependency notices",
            "audit RustSec and native vulnerabilities on exact lock",
            "generate reviewed third-party notices and SBOM",
            "commit approved lockfile and validate exact revision with locked CI",
            "independent security review and live authorized pilot acceptance",
        ],
    }

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifact", type=Path)
    args = parser.parse_args()
    try:
        report = inspect(args.artifact)
    except (OSError, ValueError, KeyError, TypeError, zipfile.BadZipFile) as exc:
        print(f"BLOCKED: evidence validation failed ({type(exc).__name__})", file=sys.stderr)
        return 2
    print(json.dumps(report, indent=2, ensure_ascii=False))
    # Deliberately nonzero: metadata triage cannot approve a release.
    return 1

if __name__ == "__main__":
    sys.exit(main())
