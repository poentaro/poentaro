#!/usr/bin/env bash
set -euo pipefail

fail() {
  echo "$*" >&2
  exit 1
}

action=$1
issue=$2
[[ $issue =~ ^[1-9][0-9]*$ ]] || fail "Expected a positive issue number."

common=$(git rev-parse --path-format=absolute --git-common-dir)
pool=$(dirname "$common")/.worktrees
branch=issue-$issue
worker=crates/live-share-worker
state=$worker/.wrangler

select_slot() {
  [[ $1 =~ ^[1-9][0-9]*$ ]] || fail "Expected a positive slot number."
  slot=$pool/slot-$1
  lock=$slot.lock
  cache=$slot.cache
}

lock_info() {
  printf 'issue=%s\nsession=%s\npid=%s\nclaimed_at=%s\n' \
    "$issue" "${SLOT_SESSION_ID:-${HERDR_PANE_ID:-manual}}" "$PPID" "$(date -u +%FT%TZ)"
}

# Cargo reads config from every parent directory, so this caps each build and
# test run in any slot without the agent having to set up its shell. The main
# checkout and CI, which are outside the pool, keep every core.
limit_cargo() {
  local cores jobs config
  cores=$(getconf _NPROCESSORS_ONLN)
  jobs=$((cores > $1 ? cores / $1 : 1))
  mkdir -p "$pool/.cargo"
  config=$(mktemp "$pool/.cargo/config.XXXXXX")
  printf '[build]\njobs = %s\n\n[env]\nRUST_TEST_THREADS = "%s"\n' "$jobs" "$jobs" > "$config"
  mv "$config" "$pool/.cargo/config.toml"
}

assert_claimed() {
  [[ -f $lock/owner ]] && grep -Fxq "issue=$issue" "$lock/owner" ||
    fail "Slot $3 is not claimed for issue #$issue."
}

case "$action" in
  claim)
    count=${WORKTREE_POOL_SIZE:-4}
    [[ $count =~ ^[1-9][0-9]*$ ]] || fail "Expected a positive WORKTREE_POOL_SIZE."
    mkdir -p "$pool"
    limit_cargo "$count"
    git fetch origin master >&2
    # The branch name also prevents claiming the same issue in two slots.
    lease=$pool/$branch.lock
    mkdir "$lease" 2>/dev/null || fail "Issue #$issue already has a claim."
    trap 'rmdir "$lease"' EXIT
    for ((number = 1; number <= count; number++)); do
      select_slot "$number"
      if ! mkdir "$lock" 2>/dev/null; then
        continue
      fi
      lock_info > "$lock/owner"
      echo "Claiming slot $number for issue #$issue at $slot" >&2
      if git show-ref --verify --quiet "refs/heads/$branch"; then
        rm "$lock/owner"
        rmdir "$lock"
        fail "Branch $branch already exists."
      fi
      if [[ -e $slot ]]; then
        [[ -f $slot/.git ]] || fail "Slot path exists without a worktree: $slot."
        git -C "$slot" switch --no-track --create "$branch" origin/master >&2
      else
        git worktree add --no-track -b "$branch" "$slot" origin/master >&2
      fi
      echo "$slot"
      exit 0
    done
    fail "All $count worktree slots are busy."
    ;;
  setup|release)
    select_slot "${3:-}"
    assert_claimed "$@"
    [[ -f $slot/.git ]] || fail "Slot $3 has no registered worktree."
    # Serialize repeated setup/release requests. Leave the owner record in
    # place on errors so no other issue can claim a partially cleaned slot.
    operation=$pool/.slot-$3-operation
    mkdir "$operation" 2>/dev/null || fail "Slot $3 already has an operation in progress."
    trap 'rmdir "$operation"' EXIT
    assert_claimed "$@"
    current_branch=$(git -C "$slot" branch --show-current)
    if [[ $action == setup ]]; then
      [[ $current_branch == "$branch" ]] || fail "Expected branch $branch in slot $3."
    else
      [[ $current_branch == "$branch" || -z $current_branch ]] ||
        fail "Unexpected branch $current_branch in slot $3."
    fi

    # Check processes whose working directory is inside this slot, regardless
    # of port. Invoke setup/release from outside the slot.
    processes=$(lsof -d cwd -Fn 2>/dev/null || true)
    if printf '%s\n' "$processes" | awk -v slot="$slot" '
      $0 == "n" slot || index($0, "n" slot "/") == 1 { found = 1 }
      END { exit !found }
    '; then
      fail "A process is still using $slot. Stop its servers and leave the slot first."
    fi

    cd "$slot"
    if [[ $action == setup ]]; then
      seed=${4:-local}
      [[ $seed == local || $seed == prod ]] || fail "Expected local or prod seed."
      mkdir -p -m 700 "$cache"
      dependencies=$(git ls-tree HEAD -- mise.toml web/package.json web/pnpm-lock.yaml \
        web/.pnpmfile.cjs "$worker/package.json" "$worker/pnpm-lock.yaml" | git hash-object --stdin)
      database=$(git ls-tree HEAD -- live-share-worker/migrations "$worker/deploy.json" \
        "$worker/scripts/apply-local-migrations.sh" | git hash-object --stdin)
      if [[ $(cat "$cache/dependencies" 2>/dev/null || true) != "$dependencies" ||
        ! -d web/node_modules || ! -d $worker/node_modules ]]; then
        just worktree-install
        printf '%s\n' "$dependencies" > "$cache/dependencies"
      fi
      CARGO_TARGET_DIR="$slot/target" just worktree-build
      # Reuse the production baseline for later production handoffs. Local
      # testing uses the separate schema-only baseline.
      baseline=$cache/$seed
      if [[ $(cat "$baseline/schema" 2>/dev/null || true) != "$database" ||
        ! -d $baseline/state ]]; then
        rm -rf -- "$state"
        (cd "$worker" && scripts/apply-local-migrations.sh)
        if [[ $seed == prod ]]; then
          just copy-prod-db
        fi
        snapshot=$(mktemp -d "$cache/snapshot.XXXXXX")
        cp -Rp "$state" "$snapshot/state"
        printf '%s\n' "$database" > "$snapshot/schema"
        rm -rf -- "$baseline"
        mv "$snapshot" "$baseline"
      else
        rm -rf -- "$state"
        cp -Rp "$baseline/state" "$state"
      fi
      printf '%s\n' "$baseline" > "$lock/baseline"
    else
      git clean -ffdx -e /target/ -e /node_modules/ -e /web/node_modules/ \
        -e "/$worker/node_modules/"
      git switch --discard-changes --detach origin/master
      git clean -ffdx -e /target/ -e /node_modules/ -e /web/node_modules/ \
        -e "/$worker/node_modules/"
      if [[ -f $lock/baseline ]]; then
        baseline=$(cat "$lock/baseline")
        mkdir -p "$worker"
        cp -Rp "$baseline/state" "$state"
      fi
      if git show-ref --verify --quiet "refs/heads/$branch"; then
        git branch -D "$branch"
      fi
      rm -f "$lock/owner" "$lock/baseline"
      rmdir "$lock"
    fi
    ;;
  *) fail "Unknown slot action: $action" ;;
esac
