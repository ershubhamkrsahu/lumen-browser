#!/usr/bin/env bash
set -euo pipefail
exec ./bench/helium-ten-tab.sh "${1:?usage: helium-one-tab.sh OUTPUT.jsonl}" 1
