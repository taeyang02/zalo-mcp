"""Emit a resolved dependency inventory; no license or vulnerability PASS is implied."""
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1"], cwd=ROOT
))
packages = []
for package in metadata["packages"]:
    if package["source"] is None:
        continue
    packages.append({key: package.get(key) for key in (
        "name", "version", "source", "license", "license_file", "repository"
    )})
packages.sort(key=lambda p: (p["name"], p["version"]))
out = ROOT / "artifacts"
out.mkdir(exist_ok=True)
(out / "dependency-inventory.json").write_text(
    json.dumps({"status":"REVIEW_REQUIRED","packages":packages}, indent=2) + "\n"
)
print(f"Dependency inventory: {len(packages)} entries; manual and native license review required.")
