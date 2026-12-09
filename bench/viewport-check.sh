#!/usr/bin/env bash
set -euo pipefail
output=${1:-artifacts/viewport-check.jsonl}

for requested in 800x600 1400x900; do
  state_dir=$(mktemp -d /tmp/lumen-viewport-state-XXXXXX)
  log_file=$(mktemp /tmp/lumen-viewport-log-XXXXXX)
  XDG_STATE_HOME="$state_dir" LUMEN_WINDOW_SIZE="$requested" LUMEN_VIEWPORT_CHECK=1 \
    ./scripts/env.sh target/release/lumen-browser >"$log_file" 2>&1 &
  pid=$!
  trap 'kill "$pid" 2>/dev/null || true' EXIT
  for _ in $(seq 1 30); do
    if grep -q 'VIEWPORT_CHECK reason=launch' "$log_file"; then break; fi
    sleep 0.25
  done
  line=$(grep 'VIEWPORT_CHECK reason=launch' "$log_file" | tail -1)
  [[ -n "$line" ]] || { cat "$log_file" >&2; exit 1; }
  jq -cn --arg requested "$requested" --arg observation "$line" \
    '{requested:$requested,observation:$observation}' >>"$output"
  kill "$pid" 2>/dev/null || true
  trap - EXIT
done
