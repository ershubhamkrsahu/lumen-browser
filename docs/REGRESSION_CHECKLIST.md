# Refactoring regression checklist

Run from the repository root unless noted. This is a behavior checklist, not authorization to change feature behavior.

## Automated baseline

- [x] `cargo test --locked`
- [x] `cargo build --release --locked`
- [x] `cargo fmt --all -- --check`
- [x] `cd ui && bun test` (11 tests, 53 assertions)
- [x] `cd ui && bun run build` (includes `tsc --noEmit`)
- [ ] No lint command is configured in `ui/package.json` or the Rust project.

## Browser smoke coverage

The repository includes `scripts/accept-chrome-layout.py`, `scripts/accept-omnibox-focus.sh`, `scripts/accept-closed-tab-recovery.sh`, and `scripts/check-settings-crash.py`. They launch the installed application and interact with the live Wayland desktop. A Lumen process was already running in the user desktop session during baseline and final verification, so these scripts were not run to avoid interfering with it. GUI behavior, screenshot comparison, and runtime performance remain unverified until an isolated desktop session is available.

## Feature and boundary review

- [ ] Startup modes, local fixture default, profile mode, and shutdown cleanup.
- [ ] Tab creation, activation, close-last-tab behavior, pin/group metadata, discard eligibility, and restoration.
- [ ] Address normalization, search provider, navigation allowlist, back/forward/reload/stop, and find.
- [ ] Sidebar layout/side/collapse/hover sensors, toolbar auto-hide, focus and keyboard shortcuts.
- [ ] Settings in-panel navigation, preferences, theme, import/export, and persistence compatibility.
- [ ] Downloads: destination prompt/default folder, progress, cancel/retry/open, and partial transfer handling.
- [ ] Privacy: trusted versus content IPC, permission defaults, filter/exceptions, and time-range cleanup.
- [ ] History, bookmarks, private mode, named sessions, recently closed tabs, and site zoom.
- [ ] React/Rust `BrowserState` and `BrowserCommand` wire compatibility; shell and content IPC subsets.
- [ ] GTK/WebKitGTK callbacks, object lifetimes, weak references, and `RefCell` borrow scopes.
- [ ] UI keyboard accessibility, focus return, component keys/effects, media queries, CSS order and appearance.

After each extraction, run the automated checks relevant to that language and inspect the diff for changed literals, conditions, command names, serde annotations, CSS declarations, and JSX structure. At the end, repeat the full automated baseline and safe runtime checks. Do not mark a desktop-only item verified if it was not exercised.
