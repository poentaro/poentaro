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

# Inline comments come from the REST API: GitHub wraps each one, even a reply
# in a thread, in a review with an empty body, so reviews alone can't tell
# who wrote it. Reviews count only when they say something on their own.
events() {
  local pr_json inline_json
  pr_json=$(gh pr view "$pr" --repo "$repo" --json state,comments,reviews)
  inline_json=$(gh api --paginate "repos/$repo/pulls/$pr/comments" --jq '.[]' | jq -s .)
  jq --argjson inline "$inline_json" --arg marker "$marker" '
    {state, events: [
      (.comments[] | {kind: "comment", id, author: .author.login, body, url}),
      (.reviews[] | select(.body != "" or .state != "COMMENTED")
        | {kind: "review", id, author: .author.login, state, body}),
      ($inline[] | {kind: "inline-comment", id: (.id | tostring),
        reply_to: (.in_reply_to_id // .id), author: .user.login,
        path, line, body, url: .html_url})
      | select(.body | contains($marker) | not)
    ]}' <<<"$pr_json"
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
