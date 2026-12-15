#!/usr/bin/env python3
"""Picks which e2e features CI runs, and over how many shards.

Pull requests run smoke, changed and impacted features. Merge groups run
smoke features. The post-merge workflow runs the full suite.

Writes `shards` (a JSON list for the job matrix), `shard-total` and `filter`
(space-separated Playwright file filters, empty for the whole suite) to
$GITHUB_OUTPUT, or prints them when that isn't set.
"""

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

FEATURES_DIR = "web/e2e/features"
FULL_SHARDS = 6
SUBSET_SHARDS = 2

FEATURE_NAME = re.compile(r"[A-Za-z0-9_-]+")


def changed_files(base_sha: str, head: str) -> list[str]:
    if subprocess.run(
        ["git", "cat-file", "-e", f"{base_sha}^{{commit}}"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    ).returncode:
        subprocess.run(["git", "fetch", "--depth=1", "origin", base_sha], check=True)
    diff = subprocess.run(
        ["git", "diff", "--name-only", "--no-renames", "-z", base_sha, head],
        check=True,
        capture_output=True,
        text=True,
    )
    return diff.stdout.rstrip("\0").split("\0") if diff.stdout else []


def tagged_features(tag: str) -> set[str]:
    return {
        path.stem
        for path in Path(FEATURES_DIR).glob("*.feature")
        if any(
            line.lstrip().startswith("@") and tag in line.split()
            for line in path.read_text().splitlines()
        )
    }


def touched_features(files: list[str]) -> set[str]:
    return {
        Path(file).stem
        for file in files
        if file.startswith(f"{FEATURES_DIR}/")
        and file.endswith(".feature")
        and Path(file).exists()
    }


def impacted_features(files: set[str], map_path: Path) -> set[str] | None:
    if not files:
        return set()
    try:
        coverage = json.loads(map_path.read_text())
        if not isinstance(coverage, dict) or not all(
            isinstance(paths, list) and all(isinstance(path, str) for path in paths)
            for paths in coverage.values()
        ):
            raise ValueError("expected a feature-to-files mapping")
    except (OSError, ValueError) as error:
        print(f"select-e2e: no usable coverage map ({error}); running all features", file=sys.stderr)
        return None

    live_features = {path.stem for path in Path(FEATURES_DIR).glob("*.feature")}
    measured = live_features & coverage.keys()
    unknown = files - {path for name in measured for path in coverage[name]}
    if unknown:
        print(f"select-e2e: source files missing from coverage: {sorted(unknown)}", file=sys.stderr)
        return None
    # Features added since the last green run have no coverage history yet.
    return (live_features - measured) | {
        name for name in measured if files.intersection(coverage[name])
    }


def selection(base_sha: str | None, head: str, map_path: Path) -> dict[str, str]:
    full = {"shard-total": str(FULL_SHARDS), "filter": ""}
    if base_sha is None:
        return full
    changed = changed_files(base_sha, head)
    source_files = {file for file in changed if file.startswith("web/src/")}
    impacted = impacted_features(source_files, map_path)
    if impacted is None:
        return full
    rust = any(file.startswith(("src/", "crates/poentaro-wasm/")) for file in changed)
    rust_features = tagged_features("@rust-core") if rust else set()
    return feature_selection(tagged_features("@smoke") | touched_features(changed) | impacted | rust_features)


def feature_selection(selected: set[str]) -> dict[str, str]:
    features = sorted(selected)
    if not features:
        sys.exit("select-e2e: targeted run requires at least one feature")
    unsafe = [name for name in features if not FEATURE_NAME.fullmatch(name)]
    if unsafe:
        sys.exit(f"select-e2e: unexpected feature file names: {unsafe}")
    # Playwright reads each filter as a regex over the generated spec's path;
    # the leading `/` stops `share` from also matching `folder-share`.
    return {
        "shard-total": str(SUBSET_SHARDS),
        "filter": " ".join(rf"/{name}\.feature\.spec" for name in features),
    }


def main() -> None:
    os.chdir(Path(__file__).resolve().parent.parent)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", help="base commit for a local dry run")
    parser.add_argument("--head", default="HEAD", help="head commit for a local dry run")
    parser.add_argument("--impact-map", type=Path, default=Path("e2e-impact.json"))
    args = parser.parse_args()
    event_name = os.environ.get("GITHUB_EVENT_NAME")
    if args.base is not None:
        chosen = selection(args.base, args.head, args.impact_map)
    elif event_name == "merge_group":
        chosen = feature_selection(tagged_features("@smoke"))
    elif event_name == "pull_request":
        event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text())
        chosen = selection(event["pull_request"]["base"]["sha"], args.head, args.impact_map)
    else:
        chosen = selection(None, args.head, args.impact_map)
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
