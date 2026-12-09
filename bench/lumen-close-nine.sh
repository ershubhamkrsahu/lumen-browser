#!/usr/bin/env bash
set -euo pipefail
output=${1:?usage: lumen-close-nine.sh OUTPUT.jsonl}
state_dir=$(mktemp -d /tmp/lumen-close-nine-state-XXXXXX)
log_file=$(mktemp /tmp/lumen-close-nine-log-XXXXXX)
XDG_STATE_HOME="$state_dir" LUMEN_BENCHMARK=ten-tabs-close-nine \
  ./scripts/env.sh target/release/lumen-browser >"$log_file" 2>&1 &
root_pid=$!
trap 'kill "$root_pid" 2>/dev/null || true' EXIT
for _ in $(seq 1 80); do
  if grep -q 'BENCHMARK_CLOSED' "$log_file"; then break; fi
  sleep 0.25
done
grep -q 'BENCHMARK_CLOSED' "$log_file"
sleep 2
printf '{"browser":"lumen","checkpoint":"after_close_nine","sample":%s}\n' \
  "$(./bench/pss.sh "$root_pid")" >>"$output"
