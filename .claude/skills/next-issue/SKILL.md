---
name: next-issue
description: Work on the next open GitHub issue that no agent has taken yet — claim it with a comment, implement it in a reusable worktree slot, and open a PR whose description has annotated desktop and mobile before/after screenshots for UI changes, then hand over a local server with production data and a fixture that demonstrates the change, and respond to PR comments until it is merged. Use when asked to "work on the next issue" or when the user approves its PR for CI follow-through and merge.
---

# Next issue

1. Pick the next open issue that isn't already being worked on by an agent
   (no "taken" comment, no open PR for it).
2. Leave a comment on the issue saying it's taken.
3. Run `just slot-claim <issue>` from a checkout that contains the pool
   recipes. Record the returned path and slot number. If all slots are
   busy, wait or report that the pool is full. Implement the issue in
   the claimed slot and open the PR from its `issue-<issue>` branch.
   See “Building in multiple worktrees” in `AGENTS.md` for setup and
   stale claim recovery.
4. For UI changes, include two annotated before/after screenshot pairs in the
   PR description, one captured at a desktop viewport and one at a mobile
   viewport. Label each view and each before/after image. Use the same viewport
   and comparable app state within each pair, and mark the changed area
   (e.g. with a red box).
5. Hand over the local test setup using the steps below.
6. Wait for PR events using the steps below. The user follows many agent
   sessions at once, so the PR is where they talk to this one.

## Waiting for PR events

After the handoff, and after handling each event, run
`.claude/skills/next-issue/wait-for-pr-event.sh <n>` in the background, so the
session wakes when it exits instead of polling. It exits on a new PR comment
or review, or when the PR is merged or closed, and prints those events as
JSON. Keep waiting until the cleanup below is done.

- **Mark your own posts.** You post from the user's GitHub account, so every
  PR comment or review you write must contain `<!-- agent -->`; the script
  skips those. Without it, your replies would wake you.
- **Comment, review or inline comment:** act on it: answer a question, or
  change the code, push, and refresh the screenshots or local fixture when
  they no longer match. Then reply where it was asked:
  - comment or review: `gh pr comment <n> --repo poentaro/poentaro --body ...`
  - inline comment: in its thread, with
    `gh api repos/poentaro/poentaro/pulls/<n>/comments/<reply_to>/replies -f body=...`
    (`reply_to` is in the event)

  An approval there ("approved", "lgtm", "ship it", or an approving review)
  starts "Once the user approves the PR".
- **Merged:** go to step 3 of "Once the user approves the PR", even if the
  user merged it themselves.
- **Closed without merging:** ask on the PR whether to clean up, and wait.

## Local test handoff

Do this for the initial PR handoff and whenever the user asks to start or
restart the dev server to try the PR. Start both the web app and the local
live-share worker from the claimed slot. Use `lsof -nP -iTCP:<port> -sTCP:LISTEN` and inspect the
listener’s working directory and command before reusing it. A matching
slot path can belong to a previous issue, so check the claim’s issue
number and current branch too. Leave the verified instance running for the user. Follow “Running the app locally”
and “Set up the test fixture for the user” in that worktree’s `AGENTS.md`.

1. Before the first server startup, run `just slot-setup <issue> <slot> prod`
   from outside the slot. It prepares the build and restores the slot’s
   production data baseline for the current schema. Run it before creating
   fixtures, since it replaces local data. For a restart during the same
   claim, reuse the prepared database. Write fixtures only to the local copy.
2. Prepare the local state that demonstrates the PR. Reuse the screenshot or
   regression fixture when possible. Create or update the relevant local file,
   records, or settings as needed. Automatically sign
   in as `hou32hou@gmail.com` using that account's identity in the local copy
   of production, even when the fixture can be opened anonymously. Follow
   the local session setup in `AGENTS.md` with a fresh token bound to the
   local worker. Serve the signed-in preview on loopback and keep tokens and
   scratch configuration out of the PR.
3. Build the URL using the actual Vite port. If the fixture is a file, include
   its URL-encoded name in `?file=<name>` and add any other supported URL
   state that opens the relevant view. If the chat client drops a URL fragment,
   use a temporary local path that opens the fixture.
4. Open the exact URL in a fresh browser and confirm it reaches the prepared
   fixture already signed in as the requested account. Verify it without
   relying on state seeded by a test runner. Give the user that URL, a plain
   address they can paste if the chat client blocks the link, and any
   remaining steps to see the change.

## Once the user approves the PR

When the user says "approved", "lgtm", or "ship it" in chat or in a PR
comment, or leaves an approving GitHub review, treat that as authorization to take the active PR
through CI and merge it. Continue in the same turn until GitHub confirms the
merge. Ask again only if resolving a failure would materially change what
the user approved or a blocker requires their input.

1. **Watch CI and fix failures.** Confirm the PR targets `master`.
   For a stacked PR, wait for its prerequisite PR to merge, then confirm the
   intended base. Use `gh pr checks <n> --repo poentaro/poentaro --watch`.
   On failure, read the logs with `gh run view <run-id> --log-failed`,
   fix the cause in the PR worktree, commit and push, and watch CI for the
   new head. Investigate e2e failures and rerun a job only for a confirmed
   transient failure. Resolve merge conflicts in the worktree and wait for
   CI on the updated head.
2. **Squash-merge after CI passes.** Confirm the expected PR CI workflow ran
   successfully on the current head and all required checks passed. Then use
   `gh pr merge <n> --repo poentaro/poentaro --squash --match-head-commit <sha>`
   with the verified SHA. If the head changes, watch the new head before
   merging. If GitHub queues the merge, stay on it until the PR is merged.
3. **Notify on merge.** When `gh pr view <n> --json state` reports `MERGED`,
   send a push notification and tell the user the PR is merged, both in chat
   and in a PR comment, then ask them to reply "ok" (in chat or on the PR)
   to start the cleanup. Keep waiting for PR events and do nothing more
   until they do.
4. **Clean up** after the "ok":
   - Stop every server started for this issue (dev servers from `just dev`,
     `cf dev` workers, Vite, Playwright runs), checking with `lsof -i` that
     their ports are free.
   - Remove the worktree (`git worktree remove <path>`, then
     `git worktree prune`) and delete the local branch; the remote branch is
     deleted on merge, otherwise delete it too.
   - Delete temporary repos, clones and scratch files made for the issue
     (e.g. the fixture scripts and scratch Vite config in the scratchpad, or
     anything in `/tmp`).
   - In the main checkout, `git fetch` and fast-forward `master` only if it
     has no local changes; other sessions may share that tree.
   - Stop the PR event watcher and delete its state file
     (`$TMPDIR/next-issue-pr-<n>-seen`).
   - Report what was removed and anything left behind on purpose.
5. **Close this herdr pane** as the very last action, since it ends this
   session: `herdr pane close "$HERDR_PANE_ID"`. Skip it if `HERDR_PANE_ID`
   is unset (not running inside herdr).
