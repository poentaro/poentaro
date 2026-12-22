---
title: "A deleted file gives up its name, so the bin is keyed by file id and may hold several files from one path"
author: Wongjiahau
date: 2026-12-22
branch: issue-392
cost: { minutes: 10, tokens: 27941 }
id: l-415c79c4
scope: repo
status: active
src: agent
touches:
  - src/file_tree/store_state.rs
  - src/file_tree/file_ops.rs
  - crates/cloud-outbox/src/scheduling.rs
  - crates/live-share-worker/src/naming.rs
---

## Decided
A file in the bin no longer holds its path. Issue #392 asks that a new file can take the name of a deleted one, so only live files are unique by path, on the server and in the browser. Several files in the bin may share one path. The bin is therefore keyed by file id, not by path. Restoring a file whose path is taken again gives it a free name ("a 2").

This replaces the earlier rule that a move or create onto a trashed file's path is refused as taken.

In the code: migration `0013_binned_files_free_their_path.sql` (partial unique index `idx_files_owner_live_name`), `BinnedFile` in `src/file_tree/store_state.rs`, `waits_for_a_path` in `crates/cloud-outbox/src/scheduling.rs`.

## Tried and ruled out
Renaming the deleted file aside when its name is reused. It would lose the original path that restore needs, and write to a file the user did not touch.

## Watch out
- The outbox sends files' messages independently, so a create could overtake the delete that freed its name and come back renamed. Creates, renames and batches wait for earlier deletes; restores wait for all earlier structural work. Lanes stopped for the user are not waited for, or one conflict would block every new file. Messages of the same millisecond are not ordered: making ties wait can deadlock with a batch rename.
- The bin list shows no deletion time, so two deleted files from one path look identical there.
- Starting `cf dev` in a worktree without `CARGO_TARGET_DIR="$PWD/target"` can build the worker from another worktree's shared target. The sign is every `/app` request answering 409 "Poentaro was updated".
