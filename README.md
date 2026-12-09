# Lumen Browser

Lumen is a Rust Linux browser prototype investigating Helium-like tab behavior with a small, measured shell. It is intentionally restricted to controlled local fixtures until the embedded-engine security review is complete.

## Build and run

Requires Rust stable, GTK/WebKit development libraries, and a Wayland or X11 session. The intended commands are:

```sh
source "$HOME/.cargo/env"
LUMEN_SYSROOT=/path/to/system-or-user-webkit-sysroot ./scripts/env.sh cargo build --release
LUMEN_SYSROOT=/path/to/system-or-user-webkit-sysroot ./scripts/env.sh cargo run --release
LUMEN_SYSROOT=/path/to/system-or-user-webkit-sysroot ./scripts/env.sh cargo test
```

## Install for the app launcher

From this checkout, run:

```sh
./scripts/install-user.sh
```

This installs `~/.local/bin/lumen-browser` and a `Lumen Browser` desktop entry
under `~/.local/share/applications`. The entry launches `lumen-browser
--profile`, which enables the restricted HTTPS preview without inheriting
terminal variables. The browsing profile stores session, bookmarks, and
history in `~/.local/state/lumen-browser/lumen-browser-state.json`; WebKit
cache data uses `~/.cache/lumen-browser`. Development remains local-only with:

```sh
LUMEN_SYSROOT=/path/to/system-or-user-webkit-sysroot \
  ./scripts/env.sh cargo run --release -- --local-fixtures
```

Run the install command again to update the installed binary and desktop entry.

The address bar accepts HTTPS URLs, bare domains, and search text. Searches use
DuckDuckGo by default (`https://duckduckgo.com/?q={query}`); change the template
from the in-app Settings window. Ctrl+T/W/Shift+T create, close, and reopen
tabs; Ctrl+Tab and Ctrl+Shift+Tab cycle tabs; Ctrl+L focuses the address bar;
Ctrl+R reloads; and Ctrl+D toggles a bookmark. Bookmarks and searchable history
are available from the native toolbar and persist in the browsing profile.

Settings is opened from the native toolbar. Its search field recognizes
`zoom`, `camera`, `startup`, and `sleeping tabs`; zoom changes apply immediately
and persist, while category rows identify controls still awaiting their engine
or UI implementation.

The browser chrome uses native GTK 3.24 widgets and symbolic icons. The active
tab has a selected-color outline, the address bar expands between navigation
and site controls, and private windows show a persistent `Private window`
label. Icon-only controls expose accessible names and tooltips. For a clean UI
demo using disposable local state, run:

```sh
state_dir=$(mktemp -d /tmp/lumen-ui-state-XXXXXX)
XDG_STATE_HOME="$state_dir" XDG_CACHE_HOME="$state_dir/cache" \
  LUMEN_UI_DEMO=1 ./target/release/lumen-browser
```

Reference captures from the release build are kept in `artifacts/ui-five-tabs.png`,
`artifacts/ui-settings-dark.png`, `artifacts/ui-settings-light.png`, and
`artifacts/ui-privacy-dark.png`.

The managed host has Rust installed. Its WebKitGTK runtime was unpacked into a user-local sysroot for compilation, but runtime helper paths are absolute; a normal host should install the distro `webkit2gtk-4.1` package instead.

## Benchmark

`bench/pss.sh` measures browser-run PSS from `/proc/$pid/smaps_rollup`; it records missing/inaccessible samples rather than treating them as zero. After a release build, repeat the ten-tab control/treatment pair with:

```sh
: > /tmp/lumen-ten-tabs.jsonl
for pair in 1 2 3 4 5; do
  ./bench/ten-tab-experiment.sh control /tmp/lumen-ten-tabs.jsonl
  ./bench/ten-tab-experiment.sh discard /tmp/lumen-ten-tabs.jsonl
done
```

The separate return-latency harness is `bench/return-latency.sh live|discarded OUTPUT.jsonl`. The automatic cap is opt-in with `LUMEN_AUTO_RECLAIM_LIMIT=2`; it remains off by default.

The ten-tab benchmark uses `fixtures/workload-01.html` through `workload-10.html`. Each fixture exposes a unique `window.lumenFixtureId` and sets `window.lumenWorkloadComplete` only after its workload finishes. The benchmark fails if all ten completion signals are not observed.

The first five-pair Helium comparison is reproducible with the release binary
and disposable profiles:

```sh
./bench/helium-ten-tab.sh artifacts/helium-ten-tab.jsonl
./bench/helium-one-tab.sh artifacts/helium-one-tab.jsonl
```

The recorded comparison matched page CSS metrics at `980x942 @ 2x`, but not
the physical compositor surface. It found Lumen lower at one tab and higher at
ten tabs; see `STATUS.md` for paired values and missing-sample accounting.
The old 35.73% one-tab result remains labeled with its original workload and
viewport and is not substituted by this experiment.

`bench/lumen-close-nine.sh` measures the separate close-nine checkpoint. The
current WebKitGTK build keeps its helper/process set alive over the measured
settling interval, so closing views is not currently presented as an immediate
PSS reduction.

## Security boundary

The current Wry/WebKitGTK prototype is not approved for general browsing: WebKitGTK's process/sandbox/site-isolation properties must be verified for the exact distro build. No certificate override, `--no-sandbox`, or single-process shortcut is used. See `docs/adr-0001-engine.md`.

## Restricted HTTPS preview

Local fixtures remain the default. The disposable preview enables only HTTPS
and localhost HTTP, forces the WebKitGTK sandbox, denies permissions, rejects
invalid TLS, blocks new-window requests, and prevents a remote page from
navigating to a local fixture. Use a disposable state directory:

```sh
state_dir=$(mktemp -d /tmp/lumen-preview-state-XXXXXX)
XDG_STATE_HOME="$state_dir" LUMEN_PREVIEW=1 LUMEN_ENABLE_NETWORK=1 \
  ./scripts/env.sh target/release/lumen-browser
```

The verified scripted check is reproducible with `LUMEN_HTTPS_CHECK=1`; it
loads `https://example.com`, follows its IANA link, goes Back, and Reloads.
Content blocking and broad site compatibility are not provided by this preview.

## React shell preview

The independently runnable React/TypeScript chrome is under `ui/`. It uses a
mock backend by default, so it never touches the real browser profile:

```sh
cd ui
bun install
bun run dev -- --host 127.0.0.1
```

Use `bun run build` for the offline static bundle. The typed `BrowserBridge`
interface is in `ui/src/types.ts`; `MockBridge` powers the standalone shell and
`RustBridge` uses Wry IPC only from the trusted `lumen-shell:` origin. The Rust
host validates that origin and command schema in `src/bridge.rs`; ordinary page
IPC is rejected. The installed launcher packages the built shell under
`~/.local/share/lumen-browser/ui` and opens React toolbar/sidebar WebViews by
default beside the Rust-owned WebKit page. The GTK path remains available with:

```sh
~/.local/bin/lumen-browser --profile --gtk-fallback
```

The native Wayland check verified Ctrl+L → `https://example.com` → Enter,
committed URL reflection, second-tab creation, Ctrl+Shift+Tab switching, and a
`739x999` page viewport matching its WebKit allocation.
In the installed React shell, the main menu opens the trusted page-area Settings
view; Escape returns to the page.
