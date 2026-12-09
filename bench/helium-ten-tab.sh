#!/usr/bin/env bash
set -euo pipefail
output=${1:?usage: helium-ten-tab.sh OUTPUT.jsonl}
count=${2:-10}
port=$((39000 + RANDOM % 1000))
profile=$(mktemp -d /tmp/lumen-helium-compare-XXXXXX)
log_file=$(mktemp /tmp/lumen-helium-compare-log-XXXXXX)
urls=()
for number in $(seq 1 "$count"); do
  printf -v index '%02d' "$number"
  urls+=("file://$PWD/fixtures/workload-${index}.html")
done
/opt/helium-browser-bin/helium --user-data-dir="$profile" --remote-debugging-port="$port" \
  --no-first-run --no-default-browser-check "${urls[@]}" >"$log_file" 2>&1 &
root_pid=$!
trap 'kill "$root_pid" 2>/dev/null || true' EXIT
node bench/helium-cdp.mjs "$port" "${urls[@]}" >>"$log_file" 2>&1 &
controller=$!
for _ in $(seq 1 100); do
  if grep -q '^HELIUM_READY ' "$log_file"; then break; fi
  if ! kill -0 "$controller" 2>/dev/null; then cat "$log_file" >&2; exit 1; fi
  sleep 0.25
done
ready=$(grep '^HELIUM_READY ' "$log_file" | tail -1 | sed 's/^HELIUM_READY //')
printf '{"browser":"helium","checkpoint":"%s_loaded","sample":%s}\n' "$count" "$(./bench/pss.sh "$root_pid")" >>"$output"
printf '{"browser":"helium","checkpoint":"ten_loaded_meta","meta":%s}\n' "$ready" >>"$output"
for _ in $(seq 1 40); do
  if grep -q '^HELIUM_AFTER_CLOSE' "$log_file"; then break; fi
  sleep 0.25
done
printf '{"browser":"helium","checkpoint":"after_close","sample":%s}\n' "$(./bench/pss.sh "$root_pid")" >>"$output"
wait "$controller"
