#!/usr/bin/env bash
set -euo pipefail
mode=${1:?usage: return-latency.sh discarded|live OUTPUT.jsonl}
output=${2:?usage: return-latency.sh discarded|live OUTPUT.jsonl}
case "$mode" in
  discarded) benchmark_mode=ten-tabs-return ;;
  live) benchmark_mode=ten-tabs-return-live ;;
  *) echo "unknown mode: $mode" >&2; exit 2 ;;
esac
state_dir=$(mktemp -d /tmp/lumen-return-state-XXXXXX)
log_file=$(mktemp /tmp/lumen-return-log-XXXXXX)
XDG_STATE_HOME="$state_dir" LUMEN_BENCHMARK="$benchmark_mode" \
  ./scripts/env.sh target/release/lumen-browser >"$log_file" 2>&1 &
root_pid=$!
trap 'kill "$root_pid" 2>/dev/null || true' EXIT
for _ in $(seq 1 80); do
  if grep -q 'BENCHMARK_RETURN' "$log_file"; then break; fi
  sleep 0.25
done
grep 'BENCHMARK_RETURN' "$log_file" | tail -1 | awk -v mode="$mode" '{split($2, value, "="); printf "{\"mode\":\"%s\",\"latency_ms\":%s}\n", mode, value[2]}' >>"$output"
