#!/usr/bin/env bash
set -euo pipefail
echo 'Lumen benchmark harness: run this sampler against the isolated browser root PID.'
echo 'Command: ./bench/pss.sh <browser-root-pid>'
echo 'Output is JSON with aggregate PSS MiB, swap MiB, process count, and missing samples.'
