#!/usr/bin/env python3
"""Fails when the Synced Share worker build reads a file that its deploy
workflow's `paths` filter doesn't cover.

The worker embeds the score parser (and more) from the root crate, so a
change outside `crates/live-share-worker/` can change what it does. If such a
file isn't in `.github/workflows/live-share-worker.yml`'s `paths`, merging the
change never redeploys the worker and production silently runs old code.

Run it after `cargo check --target wasm32-unknown-unknown -p live-share-worker`:
it reads the files cargo recorded as inputs of that build (rustc dep-info, for
every `mod`, `include_str!` and `include_bytes!`, and build scripts'
`rerun-if-changed` lines) and checks each one against the filter, using
GitHub's glob rules (`*` stops at `/`, `**` doesn't, `!` excludes, the last
matching pattern wins).

    python3 scripts/check-worker-deploy-paths.py [target-dir]
"""

import json
import os
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
WORKFLOW = REPO / ".github/workflows/live-share-worker.yml"
TRIPLE = "wasm32-unknown-unknown"
# Inputs cargo reads that no dep-info lists: the manifests and lockfile pick
# dependency versions, and `mise.toml` pins Rust and `worker-build`.
ALWAYS_INPUTS = ["Cargo.toml", "Cargo.lock", "mise.toml", WORKFLOW.relative_to(REPO).as_posix()]


def workflow_paths() -> list[str]:
    """The `on.push.paths` list, read without a YAML library."""
    lines = WORKFLOW.read_text().splitlines()
    start = next(i for i, line in enumerate(lines) if line.strip() == "paths:")
    indent = len(lines[start]) - len(lines[start].lstrip())
    patterns = []
    for line in lines[start + 1 :]:
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if len(line) - len(line.lstrip()) <= indent or not stripped.startswith("- "):
            break
        patterns.append(stripped[2:].strip().strip("'\""))
    return patterns


def glob_regex(pattern: str) -> re.Pattern[str]:
    parts = re.split(r"(\*\*|\*|\?)", pattern)
    wildcards = {"**": ".*", "*": "[^/]*", "?": "[^/]?"}
    return re.compile("".join(wildcards.get(part, re.escape(part)) for part in parts) + r"\Z")


def triggers_deploy(path: str, patterns: list[str]) -> bool:
    included = False
    for pattern in patterns:
        negated = pattern.startswith("!")
        if glob_regex(pattern.lstrip("!")).match(path):
            included = not negated
    return included


def dep_info_paths(deps_dir: Path) -> set[Path]:
    paths = set()
    for dep_file in deps_dir.glob("*.d"):
        for line in dep_file.read_text().splitlines():
            if ":" not in line:
                continue
            _, deps = line.split(": ", 1) if ": " in line else (line, "")
            paths.update(Path(dep.replace("\\ ", " ")) for dep in re.split(r"(?<!\\) ", deps) if dep)
    return paths


def workspace_manifest_dirs() -> dict[str, Path]:
    metadata = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"],
        cwd=REPO,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return {package["name"]: Path(package["manifest_path"]).parent for package in json.loads(metadata)["packages"]}


def rerun_if_changed_paths(build_dir: Path) -> set[Path]:
    """Build scripts and their `rerun-if-changed` paths, resolved against the package
    directory they are relative to (workspace packages only: the rest live
    outside the repo)."""
    manifest_dirs = workspace_manifest_dirs()
    paths = set()
    for output in build_dir.glob("*/output"):
        package = output.parent.name.rsplit("-", 1)[0]
        if package not in manifest_dirs:
            continue
        # The build script itself is compiled for the host, so no wasm
        # dep-info lists it.
        paths.add(manifest_dirs[package] / "build.rs")
        for line in output.read_text(errors="replace").splitlines():
            match = re.match(r"cargo::?rerun-if-changed=(.*)", line)
            if match:
                paths.add(manifest_dirs[package] / match.group(1))
    return paths


def repo_relative(path: Path, target_dir: Path) -> str | None:
    """The path relative to the repo, or None for files outside it (registry
    and git crates) or generated into the target dir."""
    resolved = (REPO / path).resolve()
    if resolved.is_relative_to(target_dir) or not resolved.is_relative_to(REPO) or not resolved.exists():
        return None
    relative = resolved.relative_to(REPO).as_posix()
    # Build scripts watch `.git/HEAD` to stamp the commit into the build. Git's
    # own files are never part of a pushed change, so no filter can match them.
    if relative == ".git" or relative.startswith(".git/"):
        return None
    # A directory input stands for every file in it.
    return f"{relative}/any-file" if resolved.is_dir() else relative


def main() -> int:
    target_dir = Path(sys.argv[1] if len(sys.argv) > 1 else os.environ.get("CARGO_TARGET_DIR", REPO / "target"))
    target_dir = (REPO / target_dir).resolve()
    build_root = target_dir / TRIPLE / "debug"
    if not (build_root / "deps").is_dir():
        print(f"no {TRIPLE} build in {target_dir}: run `cargo check --target {TRIPLE} -p live-share-worker` first")
        return 1

    inputs = dep_info_paths(build_root / "deps") | rerun_if_changed_paths(build_root / "build")
    relative = {path for path in (repo_relative(path, target_dir) for path in inputs) if path}
    relative.update(ALWAYS_INPUTS)
    patterns = workflow_paths()
    uncovered = sorted(path for path in relative if not triggers_deploy(path, patterns))
    if uncovered:
        print(f"The worker build reads these files, but {WORKFLOW.relative_to(REPO)}'s `paths` filter")
        print("doesn't cover them, so changing them would never redeploy the worker:")
        print("\n".join(f"  {path}" for path in uncovered))
        return 1
    print(f"All {len(relative)} files the worker build reads trigger its deploy.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
