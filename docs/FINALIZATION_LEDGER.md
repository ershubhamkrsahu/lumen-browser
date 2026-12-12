# Finalization ledger

## Recovery point

- Branch: `refactor/architectural-modularization`.
- Starting HEAD: `a53d36d99f28a555a3f8c7cd8c853d749f1428aa`.
- Pre-refactor baseline: `f082143ef5a3062fdb22150a6187dea0556c2c8b` (`feat/lumen-browser` still points here).
- Existing commits are preserved; no remote is configured and this work will remain local.
- The initial repository worktree was clean. The ignored `lumen-browser-session.json` is preserved without reading its contents. `target/`, `ui/node_modules/`, and `ui/dist/assets/` are generated/ignored and preserved.
- No `AGENTS.md` exists in this repository.
- Existing baseline/current audit worktrees and release outputs are in `/tmp/lumen-audit-*`.

## Completed before this task

- Rust modularization: `src/main.rs` 7,375 to 184 lines.
- UI modularization: `ui/src/App.tsx` 2,140 to 6 lines.
- Baseline tests/builds passed (28 Rust tests; 11 UI tests, 53 assertions).
- Refactored tests/builds passed (31 Rust tests; 11 UI tests, 53 assertions).
- CSS output is byte-identical between baseline/current production builds.
- Refactored JavaScript bundle hash/size differs slightly from baseline; full semantic equivalence was not established.
- Direct audit worktrees: `/tmp/lumen-audit-baseline-f082143` and `/tmp/lumen-audit-current-a53d36d`.

## Current task progress

| Phase | Status | Notes |
| --- | --- | --- |
| Repository protection and inventory | Complete | Branch, HEAD, baseline ref, ignored paths, tracked files, instructions, manifests, runtime paths, and previous audit worktrees checked. No app/profile data read or modified. |
| Dependency and dead-code review | Complete | Removed three verified-unreachable legacy GTK windows and their sole wrapper helper (186 lines); no files or dependencies removed. All other generated assets, Codux boards, fixtures, and docs retained. |
| Explicit Rust dependency imports | Partial | `library_pages.rs` now declares its imports explicitly; 20 broader modules remain. Central `Browser` state remains cohesive but GTK lifecycle-sensitive. |
| Isolated graphical regression harness | Complete | Added `scripts/regression-audit.py`; both worktrees built with UI and locked release steps, private Sway/Wayland/D-Bus and isolated profiles. Final matched evidence is in `/tmp/lumen-regression-final12/`. |
| Functional, visual, and performance comparison | Complete with limits | Startup, resize, core tab/session commands, settings, sidebar, bookmarks/named sessions, panels, screenshots, and 1/2/5/10/20-tab PSS/CPU sampling passed headlessly. See `docs/REGRESSION_AUDIT.md` for unverified desktop features. |
| Final docs and Git review | Complete | Regression report and ledger updated; cleanup, explicit import, and harness are committed separately. Final worktree is clean. |

## Runtime environment observed

- Host: Omarchy Linux 7.3.6-11-omarchy.
- Active compositor: Hyprland 0.57.2; host Wayland socket `wayland-1`; display scale 1.25 at 2560x1440.
- Native libraries: GTK 3.24.52 and WebKitGTK 2.54.3.
- Host desktop currently has a fullscreen Helium window. Do not send input to it or change its profile.
- Sway 1.12/wlroots 0.20.1 is available. Headless mode uses `WLR_BACKENDS=headless`, its own temporary `XDG_RUNTIME_DIR`, Wayland socket, IPC socket, and 1600x1200 pixman output. Screenshot capture via `grim` passed.
- Host `weston`, `cage`, and `Xvfb` are unavailable; no system installs are planned.

## Change and verification log

- 2026-12-12: Confirmed baseline `f082143ef5a3062fdb22150a6187dea0556c2c8b`, current ref `a53d36d99f28a555a3f8c7cd8c853d749f1428aa`, branch and initially clean status. No remote configured. No user profile data read or changed.
- 2026-12-12: Audited file/module references and confirmed the legacy GTK History, Bookmarks, and Privacy windows had no callers in baseline or current code. Active in-panel routes remain. Removed those functions and `active_site` wrapper only.
- 2026-12-12: Added isolated headless runtime harness; self-check passed. First experiments exposed test-harness issues (duplicate probe commands, expected sidebar width, and a stale UI bundle); corrected the harness and discarded those runs from the report.
- 2026-12-12: Final matched build/runtime run with UI rebuild and locked release build passed on both versions. Runtime profiles and temporary compositor state were cleaned. No host compositor input or actual browser profile was used.
- 2026-12-12: `cargo fmt --all -- --check`, `cargo test --locked` (31), `cargo clippy --all-targets --locked` (warnings only), `cargo build --release --locked`, `bun test` (11/53), `bun run build`, harness self-check, UI import-cycle scan, and `git diff --check` passed.
- 2026-12-12: Task commits pass `git diff --check`; the baseline-to-reference history contains 26 trailing blank lines at EOF in UI files, confirmed to predate this audit and left unchanged.
- 2026-12-12: Replaced the `library_pages.rs` glob import with explicit imports; fmt, 31 Rust tests, Clippy, and locked release build passed again. This import-only edit followed the matched runtime pass.
- 2026-12-12: Visual comparison showed no meaningful differences in tested headless states. Performance samples were broadly comparable; startup timings were single runs and memory stayed resident in WebKit child processes after tab close in both versions.
- Commits created: `3710f3f chore(cleanup): remove unreachable legacy windows`; `1435037 test(browser): add isolated headless regression harness`; `1e92114 docs(qa): record final regression audit`; `23679d9 refactor(library): make panel imports explicit`; `ea62c1c docs(qa): record final cleanup verification`; `fa8a684 docs(qa): record pre-existing whitespace findings`. The final ledger commit contains this complete list.
- No push, merge, or release was performed.

At the earlier checkpoint, physical Hyprland input, downloads, private browsing, and privacy services remained unverified. Their final outcomes and remaining limits are recorded in the addendum below.

## Final regression verification — 2026-12-12

- Starting branch HEAD: `6de5be353370f500288d529fbc4181dfb7faf824`; baseline: `f082143ef5a3062fdb22150a6187dea0556c2c8b`.
- Completed five independent matched baseline/refactored Sway runs using the existing audit harness. Evidence and raw JSON: `/tmp/lumen-regression-five-independent/`. Runs include fresh and warm single-tab startup, 19-tab restore-to-window, 1/2/5/10/20-tab PSS/CPU, ten alternating tab activation timings, close latency, and shutdown/child cleanup.
- A same-compositor `--runs 5` experiment timed out on a later session restore. It was excluded; each accepted pair used a fresh private compositor and D-Bus session. The test harness now records warm startup, tab activation/close response, and per-run partial JSON.
- Loopback comparison passed on both revisions for transfer hash/size, cancellation and partial cleanup, truncated transfer cleanup, tracking filter/exception, cookies/local storage/site-data/history clear, permission persistence command, private isolation, and private-root cleanup. A focused follow-up verified nonempty normal storage remains isolated from a concurrent private process, survives normal restart, and is cleared correctly.
- Five-run medians and ranges, browser-behavior statuses, and the physical Hyprland checklist are in `docs/REGRESSION_AUDIT.md`.
- Final HEAD checks: Rust format, 31 Rust tests, locked release build, Clippy (known warnings only), 11 UI tests/53 assertions, UI TypeScript/production build, harness self-check, Python syntax, and `git diff --check` passed.
- Runtime comparison was performed against the modularized `a53d36d` runtime worktree. HEAD's intervening production diff consists of the audited unreachable legacy-window removal and explicit imports; those changes passed the HEAD automated checks. No production correction was needed, no additional files were removed, and no dependency or lockfile changed.
- Physical Hyprland input/fractional-scale behavior and mouse/keyboard/gesture-driven controls remain blocked to avoid interacting with the user's active desktop. Do not merge as fully verified until the manual checklist passes. No merge, tag, or push was performed.

## Local release preparation

- Added `scripts/accept-hyprland-isolated.sh`: launches a selected worktree's release binary with local fixtures only, a temporary HOME/XDG/TMP tree, a fixed 1100×760 logical size, and an opt-in layout probe. It refuses to start if any `lumen-browser` process exists. Cleanup preserves the temp profile if the app or a process carrying its isolated HOME remains alive.
- Added `docs/MANUAL_HYPRLAND_ACCEPTANCE.md` with baseline/current launch commands and the minimal physical checklist; linked it from the README and audit.
- Added `CHANGELOG.md` as a v0.1.1 draft describing an intended behavior-preserving architecture/maintenance release. The package version remains 0.1.0 pending acceptance; no tag, publish, merge, or push was made.
- Launcher shell syntax/help and a simulated active-process guard check passed. The launcher itself was not used to open a window in the active Hyprland session.
- After the user reports manual results, investigate only concrete failures, run final checks on the accepted tree, and wait for explicit authorization before the local merge.

## Application version finalization

- Requested release checkpoint: `0.0.5`.
- `Cargo.toml` is authoritative for the Rust application version; the About panel now uses `CARGO_PKG_VERSION`. The private UI package metadata mirrors `0.0.5`; `Cargo.lock`'s root `lumen-browser` entry matches.
- The v0.1.1 draft was superseded by `CHANGELOG.md` v0.0.5. Earlier ledger entries documenting that prior proposal were retained as history.
- No existing CLI version output or version-bearing desktop entry, installer configuration, or distribution artifact naming was found. No installer/update mechanism was found that interprets downgrades. Since `0.0.5` is lower than the former `0.1.0`, external SemVer-aware package tools may treat it as a downgrade; this repository has no updater or installer gate to bypass. Existing release tag/publication/manual-acceptance caveats remain.
- No dependency version, protocol version, schema identifier, data format, or historical audit reference was changed.
