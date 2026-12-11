#!/usr/bin/env python3
"""Merge per-shard browser coverage into a feature-to-source-file map."""

import argparse
from collections import defaultdict
import json
from pathlib import Path


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("shards", type=Path, nargs="+")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    coverage: dict[str, set[str]] = defaultdict(set)
    for shard in args.shards:
        for line in shard.read_text().splitlines():
            for feature, files in json.loads(line).items():
                coverage[feature].update(files)
    if not coverage or not any(coverage.values()):
        parser.exit(1, "No browser source coverage was collected.\n")
    args.output.write_text(json.dumps(
        {name: sorted(files) for name, files in coverage.items()},
        sort_keys=True,
    ) + "\n")


if __name__ == "__main__":
    main()
