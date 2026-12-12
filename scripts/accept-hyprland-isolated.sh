#!/usr/bin/env bash
set -euo pipefail

script_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)

if [[ "${1:-}" == "--help" ]]; then
  cat <<'EOF'
Run one Lumen build in the current Hyprland session with a disposable profile.

Usage: scripts/accept-hyprland-isolated.sh [path/to/target/release/lumen-browser]

The test browser uses local fixtures only. Close it normally to remove its
temporary profile. If the browser is still running at interruption, the profile
is retained so the running process never loses its data directory.
EOF
  exit 0
fi

binary=${1:-"$script_root/target/release/lumen-browser"}
if (($# > 1)); then
  echo "Usage: $0 [path/to/target/release/lumen-browser]" >&2
  exit 2
fi
for command in realpath python3; do
  if ! command -v "$command" >/dev/null; then
    echo "Required command is missing: $command" >&2
    exit 2
  fi
done
if [[ ! -x "$binary" ]]; then
  echo "Release binary is missing or not executable: $binary" >&2
  echo "Build it with: cargo build --release --locked" >&2
  exit 2
fi
binary=$(realpath "$binary")
project_root=$(cd "$(dirname "$binary")/../.." && pwd)
fixture="$project_root/fixtures/page-a.html"
if [[ ! -f "$fixture" ]]; then
  echo "Pass a release binary built from a Lumen worktree (fixtures were not found beside $binary)." >&2
  exit 2
fi
if [[ -z "${WAYLAND_DISPLAY:-}" ]] || ! command -v hyprctl >/dev/null || ! hyprctl -j monitors >/dev/null 2>&1; then
  echo "Run this script from a connected Hyprland Wayland session." >&2
  exit 2
fi

running=()
for proc in /proc/[0-9]*; do
  [[ -r "$proc/comm" ]] || continue
  IFS= read -r process_name <"$proc/comm" || true
  if [[ "$process_name" == "lumen-browser" ]]; then
    running+=("${proc##*/}")
  fi
done
if ((${#running[@]})); then
  printf 'Refusing to launch: Lumen process(es) already running: %s\n' "${running[*]}" >&2
  echo "Close the existing Lumen window(s), then run this script again." >&2
  exit 2
fi

profile_root=$(mktemp -d "${TMPDIR:-/tmp}/lumen-hyprland-accept.XXXXXX")
mkdir -p "$profile_root/home" "$profile_root/config" "$profile_root/cache" \
  "$profile_root/data" "$profile_root/state" "$profile_root/tmp"
log="$profile_root/launcher.log"
app_pid=

cleanup() {
  if [[ -n "$app_pid" ]] && kill -0 "$app_pid" 2>/dev/null; then
    echo "Lumen PID $app_pid is still running; keeping its isolated profile at $profile_root." >&2
    return
  fi
  for proc in /proc/[0-9]*; do
    [[ -r "$proc/environ" ]] || continue
    if tr '\0' '\n' <"$proc/environ" 2>/dev/null | grep -Fxq "HOME=$profile_root/home"; then
      echo "A Lumen child is still using its isolated profile; keeping it at $profile_root." >&2
      return
    fi
  done
  python3 -c 'import shutil,sys; shutil.rmtree(sys.argv[1])' "$profile_root"
}
trap cleanup EXIT

fixture_url="file://$fixture"
echo "Launching isolated Lumen from: $binary"
echo "Fixture: $fixture"
echo "Temporary profile/log/layout probe: $profile_root"
HOME="$profile_root/home" \
XDG_CONFIG_HOME="$profile_root/config" \
XDG_CACHE_HOME="$profile_root/cache" \
XDG_DATA_HOME="$profile_root/data" \
XDG_STATE_HOME="$profile_root/state" \
TMPDIR="$profile_root/tmp" \
GDK_BACKEND=wayland \
LUMEN_WINDOW_SIZE=1100x760 \
LUMEN_LAYOUT_PROBE="$profile_root/bounds.json" \
LUMEN_TRACE_POINTER=1 \
  "$binary" --profile --local-fixtures --react-native "$fixture_url" \
  >"$log" 2>&1 &
app_pid=$!

set +e
wait "$app_pid"
app_status=$?
set -e
app_pid=
exit "$app_status"
