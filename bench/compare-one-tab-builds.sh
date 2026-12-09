#!/usr/bin/env bash
set -euo pipefail

before=${1:?usage: compare-one-tab-builds.sh BEFORE_BINARY AFTER_BINARY OUTPUT.jsonl}
after=${2:?usage: compare-one-tab-builds.sh BEFORE_BINARY AFTER_BINARY OUTPUT.jsonl}
output=${3:?usage: compare-one-tab-builds.sh BEFORE_BINARY AFTER_BINARY OUTPUT.jsonl}
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
mkdir -p "$(dirname "$output")"
: >"$output"

run_one() {
  local build=$1 pair=$2 order=$3 binary=$4
  local profile log started ready sample viewport ready_ms
  profile=$(mktemp -d /tmp/lumen-ui-pair-XXXXXX)
  log=$(mktemp /tmp/lumen-ui-pair-log-XXXXXX)
  mkdir -p "$profile/share" "$profile/config" "$profile/cache" "$profile/state"
  local launch_args=()
  if [[ "${LUMEN_BENCH_REACT:-0}" == 1 ]]; then
    mkdir -p "$profile/share/lumen-browser"
    cp -a "$root/ui/dist" "$profile/share/lumen-browser/ui"
    launch_args=(--profile --react-native)
  fi
  started=$(date +%s%3N)
  HOME="$profile" XDG_DATA_HOME="$profile/share" XDG_CONFIG_HOME="$profile/config" \
    XDG_CACHE_HOME="$profile/cache" XDG_STATE_HOME="$profile/state" \
    LUMEN_BENCHMARK=one-tab LUMEN_SYSROOT="${LUMEN_SYSROOT:-}" \
    "$root/scripts/env.sh" "$binary" "${launch_args[@]}" >"$log" 2>&1 &
  local pid=$!
  for _ in $(seq 1 100); do
    if grep -q 'BENCHMARK_READY' "$log"; then break; fi
    if ! kill -0 "$pid" 2>/dev/null; then
      cat "$log" >&2
      return 1
    fi
    sleep 0.1
  done
  if ! grep -q 'BENCHMARK_READY total_tabs=1 live_views=1' "$log"; then
    cat "$log" >&2
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
    rm -rf "$profile" "$log"
    return 1
  fi
  ready=$(date +%s%3N)
  ready_ms=$((ready-started))
  viewport=$(sed -n 's/^BENCHMARK_VIEWPORT sample=//p' "$log" | tail -1)
  [[ -n "$viewport" ]] || { cat "$log" >&2; return 1; }
  sleep 2
  sample=$("$root/bench/pss.sh" "$pid")
  jq -cn --arg browser lumen --arg build "$build" \
    --arg mode "${LUMEN_BENCH_MODE:-gtk-fallback}" --argjson pair "$pair" \
    --argjson order "$order" --argjson benchmark_ready_ms "$ready_ms" \
    --argjson viewport "$viewport" --argjson sample "$sample" \
    '{browser:$browser,build:$build,mode:$mode,pair:$pair,order:$order,benchmark_ready_ms:$benchmark_ready_ms,viewport:$viewport,sample:($sample|del(.root_pid))}' >>"$output"
  kill "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
  rm -rf "$profile" "$log"
}

for pair in 1 2 3 4 5; do
  if (( pair % 2 == 1 )); then
    run_one before "$pair" 1 "$before"
    run_one after "$pair" 2 "$after"
  else
    run_one after "$pair" 1 "$after"
    run_one before "$pair" 2 "$before"
  fi
done
