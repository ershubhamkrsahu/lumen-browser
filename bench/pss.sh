#!/usr/bin/env bash
set -u
pid=${1:?usage: pss.sh PID}
if [[ ! -r /proc/$pid/smaps_rollup ]]; then echo "missing,${pid}"; exit 2; fi
awk '/^Pss:/{printf "%.3f MiB\n", $2/1024}' /proc/$pid/smaps_rollup
