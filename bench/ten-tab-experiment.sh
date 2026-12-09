#!/usr/bin/env bash
set -euo pipefail

mode=${1:?usage: ten-tab-experiment.sh control|discard OUTPUT.jsonl [AUTO_LIMIT]}
output=${2:?usage: ten-tab-experiment.sh control|discard OUTPUT.jsonl [AUTO_LIMIT]}
auto_limit=${3:-}
case "$mode" in
  control) benchmark_mode=ten-tabs-control ;;
  discard) benchmark_mode=ten-tabs-discard ;;
  *) echo "unknown mode: $mode" >&2; exit 2 ;;
esac

state_dir=$(mktemp -d /tmp/lumen-benchmark-state-XXXXXX)
log_file=$(mktemp /tmp/lumen-benchmark-log-XXXXXX)
if [[ -n "$auto_limit" ]]; then
  XDG_STATE_HOME="$state_dir" LUMEN_BENCHMARK="$benchmark_mode" \
    LUMEN_AUTO_RECLAIM_LIMIT="$auto_limit" \
    ./scripts/env.sh target/release/lumen-browser >"$log_file" 2>&1 &
else
  XDG_STATE_HOME="$state_dir" LUMEN_BENCHMARK="$benchmark_mode" \
    ./scripts/env.sh target/release/lumen-browser >"$log_file" 2>&1 &
fi
root_pid=$!
trap 'kill "$root_pid" 2>/dev/null || true' EXIT

for _ in $(seq 1 40); do
  if grep -q 'BENCHMARK_READY' "$log_file"; then break; fi
  sleep 0.25
done
grep -q 'BENCHMARK_READY' "$log_file"

for elapsed in 0 1 5; do
  [[ "$elapsed" == 0 ]] || sleep 1
  [[ "$elapsed" == 5 ]] && sleep 4
  sample=$(./bench/pss.sh "$root_pid")
  printf '{"mode":"%s","elapsed_s":%s,"sample":%s}\n' "$mode" "$elapsed" "$sample" >>"$output"
done

grep -q 'BENCHMARK_READY' "$log_file"
if [[ "$mode" == discard ]]; then
  grep -q 'BENCHMARK_DISCARDED live_views=1' "$log_file"
fi
