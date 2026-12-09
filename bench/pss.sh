#!/usr/bin/env bash
set -u
root_pid=${1:?usage: pss.sh ROOT_PID}

descendants() {
  local parent=$1 child
  for child in /proc/[0-9]*; do
    [[ -r "$child/status" ]] || continue
    if awk -v p="$parent" '$1 == "PPid:" && $2 == p { found=1 } END { exit !found }' "$child/status"; then
      echo "${child##*/}"
      descendants "${child##*/}"
    fi
  done
}

pids=("$root_pid")
while read -r pid; do [[ -n "$pid" ]] && pids+=("$pid"); done < <(descendants "$root_pid")
total_kib=0
missing=0
swap_kib=0
for pid in "${pids[@]}"; do
  if [[ -r "/proc/$pid/smaps_rollup" ]]; then
    pss=$(awk '/^Pss:/{print $2; found=1} END {if (!found) exit 1}' "/proc/$pid/smaps_rollup" 2>/dev/null) || { missing=$((missing+1)); continue; }
    total_kib=$((total_kib + pss))
  else
    missing=$((missing+1))
  fi
  if [[ -r "/proc/$pid/status" ]]; then
    swap=$(awk '/^VmSwap:/{print $2}' "/proc/$pid/status")
    [[ "$swap" =~ ^[0-9]+$ ]] && swap_kib=$((swap_kib + swap))
  fi
done
pss_mib=$(awk -v k="$total_kib" 'BEGIN { printf "%.3f", k/1024 }')
swap_mib=$(awk -v k="$swap_kib" 'BEGIN { printf "%.3f", k/1024 }')
printf '{"root_pid":%s,"processes":%s,"pss_mib":%s,"swap_mib":%s,"missing_samples":%s}\n' \
  "$root_pid" "${#pids[@]}" "$pss_mib" "$swap_mib" "$missing"
