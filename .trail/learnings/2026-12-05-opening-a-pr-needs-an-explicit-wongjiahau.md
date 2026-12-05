---
title: Opening a PR needs an explicit head branch because origin still uses the old repo name
author: Wongjiahau
date: 2026-12-05
branch: chore/next-issue-wait-pr-events
cost: { minutes: 1, tokens: 1939 }
id: l-e64d10c9
scope: repo
status: active
src: agent
---

## Decided
Pass `--head <branch>` to `gh pr create --repo poentaro/poentaro`. Without it, gh infers the head repository from `origin`, which still points at the old org name. The PR is then refused, even though the push itself goes through GitHub's redirect.

## Watch out
The error is misleading: "Head sha can't be blank ... No commits between poentaro:master and jianpu-generator:<branch>". The branch is on GitHub; check with `gh api repos/poentaro/poentaro/branches/<branch>`.

In the code:
- `git remote get-url origin` → `git@github.com:jianpu-generator/jianpu-generator.git`
- Fix: `gh pr create --repo poentaro/poentaro --base master --head <branch> ...`
