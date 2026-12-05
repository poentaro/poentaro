#!/usr/bin/env python3
"""Picks which e2e features CI runs, and over how many shards.

A pull request runs the features tagged `@smoke` plus every feature file the
pull request touches. The merge queue (and any other event) runs the whole
suite, so nothing reaches master without it. A pull request that changes the
e2e harness itself (steps, helpers, Playwright config, dependencies, this
script or the CI workflow) also runs the whole suite, since any feature may
depend on what it changed.

Usage: select-e2e.py <event-name> [<base-sha>]

Writes `shards` (a JSON list for the job matrix), `shard-total` and `filter`
(space-separated Playwright file filters, empty for the whole suite) to
$GITHUB_OUTPUT, or prints them when that isn't set.
"""

import json
import os
import re
import subprocess
import sys
from pathlib import Path

FEATURES_DIR = "web/e2e/features"
FULL_SHARDS = 6
SUBSET_SHARDS = 2

# Paths that can change how any feature behaves under test, so a pull request
# touching one runs the whole suite.
HARNESS_PATTERNS = [
    r"^web/e2e/(?!features/[^/]+\.feature$)",
    r"^web/playwright\.config\.ts$",
    r"^web/package\.json$",
    r"^web/pnpm-lock\.yaml$",
    r"^web/scripts/resolve-e2e-flakes\.ts$",
    r"^web/scripts/e2e-pass-cache-reporter\.ts$",
    r"^\.github/workflows/ci\.yml$",
    r"^scripts/select-e2e\.py$",
]

FEATURE_NAME = re.compile(r"^[A-Za-z0-9_-]+$")


def changed_files(base_sha: str) -> list[str]:
    diff = subprocess.run(
        ["git", "diff", "--name-only", base_sha, "HEAD"],
        check=True,
        capture_output=True,
        text=True,
    )
    return diff.stdout.split()


def smoke_features() -> set[str]:
    return {
        path.stem
        for path in Path(FEATURES_DIR).glob("*.feature")
        if any(line.strip() == "@smoke" for line in path.read_text().splitlines())
    }


def touched_features(files: list[str]) -> set[str]:
    return {
        Path(file).stem
        for file in files
        if file.startswith(f"{FEATURES_DIR}/")
        and file.endswith(".feature")
        and Path(file).exists()
    }


def selection(event: str, base_sha: str | None) -> dict[str, str]:
    full = {"shard-total": str(FULL_SHARDS), "filter": ""}
    if event != "pull_request" or not base_sha:
        return full
    files = changed_files(base_sha)
    if any(re.search(p, f) for p in HARNESS_PATTERNS for f in files):
        return full
    features = sorted(smoke_features() | touched_features(files))
    unsafe = [name for name in features if not FEATURE_NAME.match(name)]
    if unsafe:
        sys.exit(f"select-e2e: unexpected feature file names: {unsafe}")
    # Playwright reads each filter as a regex over the generated spec's path;
    # the leading `/` stops `share` from also matching `folder-share`.
    return {
        "shard-total": str(SUBSET_SHARDS),
        "filter": " ".join(f"/{name}.feature.spec" for name in features),
    }


def main() -> None:
    os.chdir(Path(__file__).resolve().parent.parent)
    event = sys.argv[1]
    base_sha = sys.argv[2] if len(sys.argv) > 2 else None
    chosen = selection(event, base_sha)
    total = int(chosen["shard-total"])
    outputs = {"shards": json.dumps(list(range(1, total + 1))), **chosen}
    lines = "".join(f"{key}={value}\n" for key, value in outputs.items())
    github_output = os.environ.get("GITHUB_OUTPUT")
    if github_output:
        with open(github_output, "a") as out:
            out.write(lines)
    print(lines, end="")


if __name__ == "__main__":
    main()
