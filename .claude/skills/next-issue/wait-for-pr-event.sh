#!/usr/bin/env bash
# Usage: wait-for-pr-event.sh <pr-number> [poll-seconds]
#
# Blocks until the PR gets a comment or review the agent didn't write, or its
# state changes (merged or closed). Prints the new events as JSON, then exits.
#
# Seen events are remembered in a state file, so an event that arrives while
# the agent is handling the previous one is reported on the next run. The
# first run only records what is already there.
#
# The agent posts from the user's GitHub account, so its own comments are
# told apart by a marker: every comment or review the agent writes must
# contain `<!-- agent -->`.
set -euo pipefail

pr=$1
interval=${2:-60}
repo=poentaro/poentaro
marker='<!-- agent -->'
seen_file="${TMPDIR:-/tmp}/next-issue-pr-$pr-seen"

events() {
  gh pr view "$pr" --repo "$repo" --json state,comments,reviews --jq "
    {state, events: [
      (.comments[] | {kind: \"comment\", id, author: .author.login, body, url}),
      (.reviews[] | {kind: \"review\", id, author: .author.login, state, body})
      | select(.body | contains(\"$marker\") | not)
    ]}"
}

initial=$(events)
initial_state=$(jq -r .state <<<"$initial")
if [[ ! -f $seen_file ]]; then
  jq -r '.events[].id' <<<"$initial" >"$seen_file"
fi

while true; do
  current=$(events)
  new=$(jq -c --rawfile seen "$seen_file" \
    '[.events[] | select(.id as $id | ($seen | split("\n") | any(. == $id)) | not)]' \
    <<<"$current")
  state=$(jq -r .state <<<"$current")
  if [[ $new != "[]" || $state != "$initial_state" ]]; then
    jq -r '.[].id' <<<"$new" >>"$seen_file"
    jq -n --arg state "$state" --argjson events "$new" '{state: $state, events: $events}'
    exit 0
  fi
  sleep "$interval"
done
