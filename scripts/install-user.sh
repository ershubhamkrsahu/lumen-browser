#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
bin_dir="${HOME}/.local/bin"
desktop_dir="${HOME}/.local/share/applications"
binary="${bin_dir}/lumen-browser"
ui_dir="${HOME}/.local/share/lumen-browser/ui"
mkdir -p "$bin_dir" "$desktop_dir"

if [[ -z "${LUMEN_SYSROOT:-}" && -d "${HOME}/.local/lumen-sysroot" ]]; then
  LUMEN_SYSROOT="${HOME}/.local/lumen-sysroot"
fi
if [[ -n "${LUMEN_SYSROOT:-}" && -d "$LUMEN_SYSROOT" ]]; then
  LUMEN_SYSROOT="$LUMEN_SYSROOT" "$root/scripts/env.sh" cargo build --release --manifest-path "$root/Cargo.toml"
else
  cargo build --release --manifest-path "$root/Cargo.toml"
fi
install -Dm755 "$root/target/release/lumen-browser" "$binary"
if command -v bun >/dev/null 2>&1; then
  bun run --cwd "$root/ui" build >/dev/null
fi
if [[ ! -f "$root/ui/dist/index.html" ]]; then
  echo "React shell assets are missing: build ui/ with Bun before installing." >&2
  exit 1
fi
mkdir -p "$ui_dir"
find "$ui_dir" -mindepth 1 -maxdepth 1 -exec rm -rf -- {} +
cp -a "$root/ui/dist/." "$ui_dir/"
sed "s|@BINARY@|$binary|g" "$root/resources/lumen-browser.desktop.in" \
  >"${desktop_dir}/lumen-browser.desktop"
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$desktop_dir" >/dev/null 2>&1 || true
fi
printf 'Installed Lumen Browser. Launch: Lumen Browser\nBinary: %s\nDesktop entry: %s\nReact shell assets: %s\nGTK fallback: %s --profile --gtk-fallback\n' \
  "$binary" "${desktop_dir}/lumen-browser.desktop" "$ui_dir" "$binary"
