#!/usr/bin/env python3
"""Validate release inputs and report reproducible artifact version metadata."""
import os
import re
import tomllib
from pathlib import Path


def main():
    root = Path(__file__).resolve().parent.parent
    version = tomllib.loads((root / "rust/Cargo.toml").read_text())["workspace"]["package"]["version"]
    ref = os.environ.get("GITHUB_REF", "")
    tag = ref.removeprefix("refs/tags/") if ref.startswith("refs/tags/") else ""
    if tag:
        if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag):
            raise SystemExit("Release tags must be vMAJOR.MINOR.PATCH (no prerelease feed ambiguity)")
        if tag != f"v{version}":
            raise SystemExit(f"Tag {tag} does not match Cargo version {version}")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise SystemExit("Cargo version must be numeric for MSI")
    repository = os.environ.get("DISTRIBUTION_REPOSITORY") or os.environ.get("GITHUB_REPOSITORY", "benwbooth/starfox-hd")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repository):
        raise SystemExit("Invalid distribution repository")
    for key, value in {"version": version, "tag": tag, "repository": repository}.items():
        print(f"{key}={value}")
        if path := os.environ.get("GITHUB_OUTPUT"):
            with open(path, "a", encoding="utf-8") as output:
                output.write(f"{key}={value}\n")


if __name__ == "__main__":
    main()
