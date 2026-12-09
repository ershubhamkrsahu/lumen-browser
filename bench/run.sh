#!/usr/bin/env bash
set -euo pipefail
echo 'Lumen benchmark harness: PSS sampler is ready; workload driver is pending.'
echo 'Required command shape: ./bench/pss.sh <browser-parent-pid>'
echo 'Samples must include renderer, GPU, network, and helper descendants and record missing samples.'
