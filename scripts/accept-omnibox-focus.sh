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

profile=$(mktemp -d /tmp/lumen-omnibox-focus-XXXXXX)
mkdir -p "$profile/config" "$profile/cache" "$profile/state"
pid=
cleanup() {
  if [[ -n "$pid" ]] && kill -0 "$pid" 2>/dev/null; then kill "$pid" 2>/dev/null || true; fi
  python3 -c 'import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$profile"
}
trap cleanup EXIT

LUMEN_TRACE_POINTER=1 HOME="$profile" XDG_DATA_HOME="$desktop_data" \
  XDG_CONFIG_HOME="$profile/config" XDG_CACHE_HOME="$profile/cache" \
  XDG_STATE_HOME="$profile/state" gtk-launch lumen-browser >"$profile/launcher.log" 2>&1 &
for _ in $(seq 1 100); do
  for candidate in $(pgrep -x lumen-browser || true); do
    if [[ -r "/proc/$candidate/environ" ]] && tr '\0' '\n' <"/proc/$candidate/environ" | grep -Fxq "HOME=$profile"; then pid=$candidate; break; fi
  done
  [[ -n "$pid" ]] && break
  sleep 0.1
done
[[ -n "$pid" ]] || { cat "$profile/launcher.log" >&2; echo "launcher did not start Lumen" >&2; exit 1; }

address=
for _ in $(seq 1 100); do
  address=$(hyprctl clients -j | jq -r --argjson pid "$pid" '.[] | select(.pid == $pid and .class == "lumen-browser") | .address' | head -n1)
  [[ -n "$address" ]] && break
  sleep 0.1
done
[[ -n "$address" ]] || { echo "Lumen window did not appear in Hyprland" >&2; exit 1; }
hyprctl dispatch "hl.dsp.focus({ window = 'address:$address' })" >/dev/null
active_pid=$(hyprctl activewindow -j | jq -r '.pid')
[[ "$active_pid" == "$pid" ]] || { echo "could not focus the isolated Lumen window" >&2; exit 1; }

wtype -M ctrl -k l -m ctrl
for _ in $(seq 1 100); do
  if grep -Eq 'POINTER_TRACE stage=omnibox-select detail=active=true selected=0:[1-9][0-9]* length=[1-9][0-9]*' "$profile/launcher.log"; then break; fi
  if ! kill -0 "$pid" 2>/dev/null; then cat "$profile/launcher.log" >&2; echo "Lumen exited during Ctrl+L" >&2; exit 1; fi
  sleep 0.1
done
if ! grep -Eq 'POINTER_TRACE stage=omnibox-select detail=active=true selected=0:[1-9][0-9]* length=[1-9][0-9]*' "$profile/launcher.log"; then
  cat "$profile/launcher.log" >&2
  echo "Ctrl+L did not focus and select the trusted address field" >&2
  exit 1
fi
echo "PASS: gtk-launch Ctrl+L focused the trusted address field and selected its committed URL on the first startup attempt."
if [[ -n "${LUMEN_ACCEPTANCE_SCREENSHOT:-}" ]]; then
  command -v grim >/dev/null || { echo "grim is required to capture the requested screenshot" >&2; exit 2; }
  sleep 1
  geometry=$(hyprctl clients -j | jq -r --argjson pid "$pid" '.[] | select(.pid == $pid and .class == "lumen-browser") | "\(.at[0]),\(.at[1]) \(.size[0])x\(.size[1])"' | head -n1)
  mkdir -p "$(dirname "$LUMEN_ACCEPTANCE_SCREENSHOT")"
  grim -g "$geometry" "$LUMEN_ACCEPTANCE_SCREENSHOT"
fi

# wtype's text injection can collapse WebKitGTK's selection immediately after
# Ctrl+L, so explicitly reselect once to verify that the focused field accepts
# text and submits it. This extra Ctrl+A is only an injector workaround.
fixture_url="file://$(realpath fixtures/page-b.html)"
wtype -M ctrl -k a -m ctrl
wtype -d 15 "$fixture_url"
wtype -k Return
state="$profile/.local/state/lumen-browser/lumen-browser-state.json"
for _ in $(seq 1 100); do
  if [[ -f "$state" ]] && jq -e --arg url "$fixture_url" '.session.tabs | any(.url == $url)' "$state" >/dev/null; then break; fi
  if ! kill -0 "$pid" 2>/dev/null; then cat "$profile/launcher.log" >&2; echo "Lumen exited while submitting the address" >&2; exit 1; fi
  sleep 0.1
done
if [[ ! -f "$state" ]] || ! jq -e --arg url "$fixture_url" '.session.tabs | any(.url == $url)' "$state" >/dev/null; then
  cat "$profile/launcher.log" >&2
  echo "the focused address field did not navigate to the typed controlled fixture" >&2
  exit 1
fi
echo "PASS: address input accepted typed fixture text and navigated to page B (wtype used Ctrl+A as a selection workaround)."
