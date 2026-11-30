---
title: "The worker's deploy filter lists every file its build reads, and CI fails when one is missing"
author: Wongjiahau
date: 2026-11-30
branch: ci/live-share-worker-deploy-paths
cost: { minutes: 1, tokens: 1954 }
id: l-7cace9fe
scope: repo
status: active
src: agent
touches:
  - syntax.md
  - ".github/workflows/live-share-worker.yml"
  - build.rs
  - scripts/check-worker-deploy-paths.py
  - ".github/workflows/ci.yml"
---

## Decided
The Synced Share worker embeds the root crate (score parser, `syntax.md`), so its deploy must run on parser changes. Before this, it didn't, and #203–#214 never reached the agent API. The deploy `paths` filter is now an explicit list of the worker build's inputs, and a CI step checks it against cargo's dep-info, so a new input fails the PR instead of silently skipping deploys.

## Tried and ruled out
- Hand-listing parser paths (`src/parser/**`, `src/desugar.rs`): the worker reads ~455 files across `src/`, `fonts/`, `vendor/`, `syntax.md` and three path crates, and any hand list goes stale.
- A `**` filter with `!` exclusions: never misses a deploy, but redeploys on every web/docs change, and nothing tells you when an exclusion becomes wrong.

## Watch out
- If `worker-deploy-paths` fails in CI, add the listed paths to `.github/workflows/live-share-worker.yml`'s `paths`; don't silence the check.
- Build scripts are compiled for the host, so the wasm dep-info doesn't list them; the script adds each package's `build.rs` and its `rerun-if-changed` paths itself.

In the code:
- `scripts/check-worker-deploy-paths.py [target-dir]`, run after `cargo check --target wasm32-unknown-unknown -p live-share-worker` (CI step `worker-deploy-paths` in `.github/workflows/ci.yml`).
- PR #216.
