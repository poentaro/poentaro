---
title: Builds must not rewrite generated files a running dev server watches
author: Wongjiahau
date: 2026-12-11
branch: feat/screen-view-pages
cost: { minutes: 178, tokens: 617764 }
id: l-532153b9
scope: repo
status: active
src: agent
touches:
  - crates/poentaro-protocol/src/bin/poentaro-protocol-typescript.rs
  - web/package.json
  - web/vite.config.ts
  - web/src/preview.css
  - crates/live-share-worker/tests/export_web_config.rs
  - ARCHITECTURE.md
  - src/grid_layout/layout.rs
  - src/grid_layout/layout_page_heights.rs
  - src/tests/tests_render_screen_page.rs
  - web/e2e/features/preview-screen-view.feature
---

## Decided
Generated files the web app imports (the wasm package, the worker config JSON, the protocol clients) are replaced only when their contents change, and then whole: written to a temporary file and renamed, or synced with `rsync -r --checksum` from a staging folder.

## Tried and ruled out
- Deleting the generated folder and regenerating it (`rm -rf src/generated/...`): a running Vite caught the config's import missing, failed its restart, and the open tab stayed stuck until it was closed. This happened on every commit, because the pre-commit hook runs these builds.
- `rsync -a`: it copies times, so every unchanged file still looks changed to the watcher. Use `-r --checksum`.

## Watch out
- Two Vite servers in one worktree (`just dev`'s plus a scratch signed-in one) both rebuild the wasm into the same folder on every Rust edit. Run only one; `just dev-worker` gives the worker alone.
- `target/` is a symlink to a cargo target shared across worktrees, so per-worktree staging goes in `web/node_modules/.cache`, not under `target/`.

In the code: web/package.json (build:wasm-component, build:wasm-singer, build:worker-types, build:protocol), web/vite.config.ts (wasmDevPlugin), crates/live-share-worker/tests/export_web_config.rs, crates/poentaro-protocol/src/bin/poentaro-protocol-typescript.rs.
