#!/usr/bin/env bash
set -euo pipefail

real_home=${HOME:?HOME is required}
binary=${1:-"$real_home/.local/bin/lumen-browser"}
desktop_data=${XDG_DATA_HOME:-"$real_home/.local/share"}
for command in gtk-launch hyprctl jq wtype python3; do
  command -v "$command" >/dev/null || { echo "missing required command: $command" >&2; exit 2; }
done
grep -Fxq "Exec=$binary --profile --react-native %U" "$desktop_data/applications/lumen-browser.desktop" || {
  echo "desktop entry does not launch the expected installed binary" >&2
  exit 2
}
if pgrep -x lumen-browser >/dev/null; then
  echo "Close other Lumen windows before running this isolated launcher acceptance." >&2
  exit 2
fi

profile=$(mktemp -d /tmp/lumen-close-recovery-XXXXXX)
mkdir -p "$profile/config" "$profile/cache" "$profile/state"
pid=
restart_mode=
cleanup() {
  if [[ -n "$pid" ]] && kill -0 "$pid" 2>/dev/null; then
    kill "$pid" 2>/dev/null || true
  fi
  python3 -c 'import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$profile"
}
trap cleanup EXIT

launch() {
  HOME="$profile" XDG_DATA_HOME="$desktop_data" XDG_CONFIG_HOME="$profile/config" \
    XDG_CACHE_HOME="$profile/cache" XDG_STATE_HOME="$profile/state" \
    gtk-launch lumen-browser >>"$profile/launcher.log" 2>&1 &
  local launcher_pid=$!
  for _ in $(seq 1 100); do
    for candidate in $(pgrep -x lumen-browser || true); do
      if [[ -r "/proc/$candidate/environ" ]] && tr '\0' '\n' <"/proc/$candidate/environ" | grep -Fxq "HOME=$profile"; then
        pid=$candidate
        break
      fi
    done
    [[ -n "$pid" ]] && break
    kill -0 "$launcher_pid" 2>/dev/null || true
    sleep 0.1
  done
  [[ -n "$pid" ]] || { cat "$profile/launcher.log" >&2; echo "launcher did not start Lumen" >&2; return 1; }
  local address=
  for _ in $(seq 1 100); do
    address=$(hyprctl clients -j | jq -r --argjson pid "$pid" '.[] | select(.pid == $pid and .class == "lumen-browser") | .address' | head -n1)
    [[ -n "$address" ]] && break
    sleep 0.1
  done
  [[ -n "$address" ]] || { echo "Lumen window did not appear in Hyprland" >&2; return 1; }
  hyprctl dispatch "hl.dsp.focus({ window = 'address:$address' })" >/dev/null
  local active_pid
  active_pid=$(hyprctl activewindow | sed -n 's/^[[:space:]]*pid: //p' | head -n1)
  [[ "$active_pid" == "$pid" ]] || {
    echo "Wayland focus did not move to isolated Lumen (focused pid: ${active_pid:-unknown}, expected: $pid)." >&2
    return 1
  }
}

state="$profile/.local/state/lumen-browser/lumen-browser-state.json"
wait_state() {
  local tabs=$1 closed=$2
  for _ in $(seq 1 100); do
    if [[ -f "$state" ]] && jq -e --argjson tabs "$tabs" --argjson closed "$closed" \
      '(.session.tabs | length) == $tabs and (.recently_closed | length) == $closed' "$state" >/dev/null; then
      return 0
    fi
    if [[ -n "$pid" ]] && ! kill -0 "$pid" 2>/dev/null; then
      cat "$profile/launcher.log" >&2
      echo "Lumen exited while waiting for tabs=$tabs recently_closed=$closed" >&2
      return 1
    fi
    sleep 0.1
  done
  cat "$state" >&2 2>/dev/null || true
  echo "timed out waiting for tabs=$tabs recently_closed=$closed" >&2
  return 1
}

send() { wtype "$@"; sleep 0.25; }
close_window() {
  local window_address
  window_address=$(hyprctl clients -j | jq -r --argjson pid "$pid" '.[] | select(.pid == $pid and .class == "lumen-browser") | .address' | head -n1)
  if [[ -n "$window_address" ]]; then
    hyprctl dispatch "hl.dsp.window.close({ window = 'address:$window_address' })" >/dev/null 2>&1 || true
  fi
  for _ in $(seq 1 50); do
    kill -0 "$pid" 2>/dev/null || { pid=; restart_mode=window-close; return 0; }
    sleep 0.1
  done
  # Some Hyprland configurations do not expose closewindow dispatch. The
  # tab metadata is already durably written, so force-stop only this disposable
  # profile's exact process and verify recovery after relaunch.
  kill "$pid" 2>/dev/null || true
  for _ in $(seq 1 30); do
    kill -0 "$pid" 2>/dev/null || { pid=; restart_mode=process-stop; return 0; }
    sleep 0.1
  done
  echo "isolated Lumen process would not stop" >&2
  return 1
}

launch
wait_state 1 0
send -M ctrl -k t -m ctrl
wait_state 2 0
send -M ctrl -k w -m ctrl
wait_state 1 1
kill -0 "$pid"
send -M ctrl -M shift -k t -m shift -m ctrl
wait_state 2 0
echo "PASS: Ctrl+W closes exactly one tab and Ctrl+Shift+T reopens it in the running installed app."

send -M ctrl -k w -m ctrl
wait_state 1 1
close_window
launch
wait_state 1 1
send -M ctrl -M shift -k t -m shift -m ctrl
wait_state 2 0
echo "PASS: recently closed tab metadata survives full process restart and reopens from the installed launcher."
if [[ -n "${LUMEN_ACCEPTANCE_SCREENSHOT:-}" ]]; then
  command -v grim >/dev/null || { echo "grim is required to capture the requested screenshot" >&2; exit 2; }
  sleep 1.5
  geometry=$(hyprctl clients -j | jq -r --argjson pid "$pid" '.[] | select(.pid == $pid and .class == "lumen-browser") | "\(.at[0]),\(.at[1]) \(.size[0])x\(.size[1])"' | head -n1)
  [[ -n "$geometry" ]] || { echo "could not determine test window bounds" >&2; exit 1; }
  mkdir -p "$(dirname "$LUMEN_ACCEPTANCE_SCREENSHOT")"
  grim -g "$geometry" "$LUMEN_ACCEPTANCE_SCREENSHOT"
  echo "Screenshot captured at $geometry."
fi
echo "Restart path: ${restart_mode:-window-close}."
echo "Profile was isolated under /tmp and removed on exit."
