#!/usr/bin/env python3
"""Index a Debian archive after placing .deb files in pool/main/i/isik-plasma."""
from pathlib import Path
from datetime import datetime, timezone
from email.utils import format_datetime
import gzip
import hashlib
import subprocess
import sys

root = Path(sys.argv[1]).resolve()
dist = root / "dists/stable"
binary = dist / "main/binary-amd64"
binary.mkdir(parents=True, exist_ok=True)
packages = subprocess.check_output(["dpkg-scanpackages", "--multiversion", "pool", "/dev/null"], cwd=root)
(binary / "Packages").write_bytes(packages)
(binary / "Packages.gz").write_bytes(gzip.compress(packages, mtime=0))
lines = [
    "Origin: Isik Plasma", "Label: Isik Plasma", "Suite: stable",
    "Codename: stable", "Architectures: amd64", "Components: main",
    "Description: Isik Plasma packages",
    "Date: " + format_datetime(datetime.now(timezone.utc), usegmt=True), "SHA256:"
]
for path in sorted(binary.iterdir()):
    data = path.read_bytes()
    lines.append(f" {hashlib.sha256(data).hexdigest()} {len(data)} {path.relative_to(dist)}")
(dist / "Release").write_text("\n".join(lines) + "\n")
