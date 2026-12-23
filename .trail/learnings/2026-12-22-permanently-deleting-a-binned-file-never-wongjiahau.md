---
title: Permanently deleting a binned file never deletes one restored on another device
author: Wongjiahau
date: 2026-12-22
branch: issue-393
cost: { minutes: 31, tokens: 345660 }
id: l-de887b0b
scope: repo
status: active
src: agent
touches:
  - src/file_tree/file_ops.rs
  - crates/cloud-outbox/src/enqueue.rs
---

## Decided
Issue #393 was only a title. Each file in the Bin gets its own delete button that asks first. The server deletes only a file that is still in the trash. If another device restored it first, the file is kept and the deletion counts as delivered, because losing a restored score is worse than a deletion that silently didn't happen.
Queuing the deletion drops the file's unsent saves, renames and restores, so a sync stuck on one of those can't block it. Creates and trashes stay queued, because the server only deletes a file that exists and is in the trash.

## Tried and ruled out
Relying on cascade for the synced link: `shares.file_id` references the file with no cascade, so the link is deleted first in the same batch. Version history does cascade. Both were checked on staging D1.

## Watch out
In the protocol schemas an error may be declared only once. To use it in two methods, put it in an `ERRORS` group.
Opening the Bin before the wasm has loaded blanks the app. That bug was there before this change.

In the code: `delete_binned_file` (`src/file_tree/file_ops.rs`), `drop_superseded_by_deletion` (`crates/cloud-outbox/src/enqueue.rs`), `delete_trashed_file.sql`, `delete_share_of_trashed_file.sql`, `web/src/storage/cloudBackendBin.ts`.
