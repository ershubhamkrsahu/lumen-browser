# Lumen Browser regression audit

## Scope and revisions

- Refactor baseline: `f082143ef5a3062fdb22150a6187dea0556c2c8b`.
- Refactored reference: `a53d36d99f28a555a3f8c7cd8c853d749f1428aa`.
- Work branch: `refactor/architectural-modularization`.
- Final audit adds only verified dead-code cleanup and QA/documentation; the 26 commits between the baseline and reference were preserved.
- No remote push, merge, release, or dependency change was made.

Both revisions were built in separate Git worktrees with `bun install --frozen-lockfile`, `bun run build`, and `cargo build --release --locked`. The current worktree included the verified removal of unreferenced legacy GTK windows described below. After that runtime pass, `library_pages.rs` received a narrow import-only change to declare its dependencies explicitly; formatting, all Rust tests, Clippy, and a release build were rerun successfully. The final matched runtime evidence is in `/tmp/lumen-regression-final12/` (JSON results, screenshots, and logs).

## Architecture

The baseline concentrated browser behavior in `src/main.rs` (7,375 lines) and `ui/src/App.tsx` (2,140 lines). The refactor reduced these entry points to 184 and 6 lines. Current code is organized around Rust domains such as lifecycle, tabs, navigation, persistence, privacy, downloads, shell bridge/state, and GTK/React chrome. The UI is grouped into browser, settings, and page features, shared controls, hooks, and feature styles.

```text
Baseline                         Refactored
src/                             src/
  main.rs (7,375)                  main.rs (184)
  bridge.rs                        bridge.rs
  layout_probe.rs                  lifecycle.rs, tabs.rs, navigation.rs
  lib.rs                           persistence.rs, profile.rs, session.rs
                                   privacy.rs, download_manager.rs, webview.rs
                                   shell_bridge.rs, shell_state.rs, react_chrome.rs
                                   chrome_actions.rs, native_chrome.rs, ...
ui/src/                           ui/src/
  App.tsx (2,140)                  App.tsx (6)
  ui/                              features/browser/
  (flat feature components)        features/pages/
                                   features/settings/
                                   ui/, styles/, hooks/, shared state/types
```

Largest remaining cohesive files include `src/home.rs` (1,055 lines), `src/react_chrome.rs` (798), `src/webview.rs` (652), and `ui/src/features/settings/SettingsChrome.tsx` (669). `home.rs` keeps its interpolated HTML/CSS/action document intact by design. The shared `Browser` still owns GTK handles and substantial browser state; migrating that ownership would touch callback lifetimes and GTK main-thread behavior and is deferred. `library_pages.rs` now imports its dependencies explicitly; 20 broader Rust feature modules still use `use super::*` because their GTK/WebKit trait and callback dependencies need further review. A static scan found no relative-import cycles among the 61 UI source files.

No dependency or lockfile changes were introduced. The rebuilt CSS is byte-identical (71,539 bytes). The rebuilt JavaScript bundle is 324,611 bytes at baseline and 324,617 bytes after refactoring; gzip output is 95,042 and 95,081 bytes. Screenshot/runtime checks cover tested states, but bundle-size similarity alone does not prove full semantic equivalence. Current production UI bundles are rebuilt from source by the regression harness before each release build.

## Verified cleanup

Removed from the modularized current source:

| Removed code | Evidence | Kept behavior |
|---|---|---|
| `show_bookmarks_window` | No caller, dynamic name, script, build, or packaging reference; it was already unreferenced in the baseline. | `show_bookmarks` remains the active in-app Bookmarks route. |
| `show_history_window` | Same checks; already unreferenced at baseline. | `show_history` remains the active in-app History route. |
| `show_privacy_window` | Private function with no caller or dynamic reference; already unreferenced at baseline. | `show_privacy` and the active in-app Privacy route remain. |
| `active_site` wrapper | Only used by the removed Privacy window. | `active_site_from_browser` remains used by permission/protection logic. |

This removed 186 lines from two files. No complete files or dependencies were deleted. Generated assets, fixtures, tests, icons, and documentation were retained because their build, runtime, test, or user-facing role could not be disproved safely.

## Environment and isolation

- Host reported Omarchy Linux, Hyprland 0.57.2, Wayland, GTK 3.24.52, WebKitGTK 2.54.3, 2560×1440 at 1.25 scale.
- Tests ran sequentially in private headless Sway 1.12/wlroots 0.20.1 at 1600×1200 with a 1100×760 logical-size Lumen window.
- Every app run used its own temporary `HOME`, XDG config/cache/data/state roots, download location, profile, and temp directory, plus private Wayland and D-Bus sockets. `--local-fixtures` disabled network navigation. The user's browser profiles and active desktop applications were not accessed or controlled.
- The final harness removes its temporary compositor/profile roots after each run. Failed early runs were confined to temporary test directories and were not used as results.

The headless output does not reproduce the host's physical 1.25 scaling or Hyprland compositor. It verifies GTK/WebKit startup and WM resize signals under the installed native libraries, not behavior on the physical desktop.

## Functional results

| Scenario | Baseline | Refactored | Evidence/limit |
|---|---|---|---|
| Startup, initial local page, normal shutdown | PASS | PASS | Both created a 1100×760 window; app and tracked WebKit children exited. |
| Window resize 900×680 and restore 1100×760 | PASS | PASS | Sway rect and GTK probe bounds matched at both sizes. |
| React shell panels: Settings, Privacy, History, Bookmarks, Downloads | PASS | PASS | Each panel opened and was captured; native layout probe supplied commands. |
| Local fixture navigation | PASS | PASS | Address command reached `page-b.html`; navigation screenshot captured. |
| Tab creation, close, reopen, pin, and group | PASS | PASS | Persisted tab metadata and recently closed state checked. |
| Settings theme and sidebar persistence | PASS | PASS | Theme round-trip checked; sidebar widths 36, 240, and customized 180 logical pixels observed. |
| Bookmark import/removal and named session save/deletion | PASS | PASS | Temporary profile state checked after each command. |
| 1, 2, 5, 10, and 20-tab states; shutdown and session restart | PASS | PASS | Persisted tab counts checked; 19 remaining tabs restored after closing one. |
| Process cleanup | PASS | PASS | Browser and WebKit descendants exited in both runs. |
| Keyboard shortcuts, gestures, pointer interactions | NOT VERIFIED | NOT VERIFIED | Synthetic key input was unreliable in headless Sway; physical trackpad/right-button gestures were not exercised. |
| Download transfer, proxy, private-window isolation, site permissions, tracker filtering, browsing-data deletion | NOT VERIFIED | NOT VERIFIED | Network was deliberately disabled; proxy configuration is not implemented in the feature matrix. |
| Actual React-to-Rust IPC event dispatch | PARTIAL | PARTIAL | React-rendered panels were captured, but actions were injected through the existing native acceptance probe rather than real mouse/keyboard events. Typed IPC parsing is covered by Rust unit tests. |

`docs/feature-matrix.md` remains the source for feature availability and current limitations. Proxy support is marked not implemented there, so proxy testing is not applicable.

Other implemented areas not fully exercised include back/forward/reload, tab discard/search, named-session restoration, full import/export UI, wallpapers, accent/text/density/accessibility preferences, animation/hover/flicker behavior, private windows, downloads and cancellation, site permissions, tracking exceptions/filtering, site data deletion, and multiple windows.

## Visual comparison

Screenshots were taken at the same output/window size, fixture, theme, panel state, and animation settle delay. ImageMagick pixel comparisons were run after masking only the absolute worktree path in the address field and the History rows that contain path/timestamp data.

- Navigation, Settings, Privacy, Bookmarks, Downloads, and History panel/chrome comparisons had zero differing pixels after those content masks.
- Startup had 33 differing pixels out of 1,920,000 after masking the address field (0.0017%); visual inspection found no layout or style change.
- The History content rows were masked because the separate test runs intentionally produce different local paths and visit timestamps; the rest of the History page compared exactly.

This establishes headless screenshot parity for the tested states, not complete visual parity at physical display scaling or across untested menus/dialogs.

## Performance measurements

The harness sampled each tab count three times using recursive process-tree PSS from `/proc/*/smaps_rollup` and one-second CPU deltas. CPU percentages are per-core percentages and showed run-to-run variation. The visible local fixture for steady-state measurements was static; the first runtime experiment used timer-driven fixtures and was excluded.

| Tabs | Baseline PSS median (range), MiB | Refactored PSS median (range), MiB | Baseline CPU median (range), % | Refactored CPU median (range), % | Processes, baseline/current |
|---:|---:|---:|---:|---:|---:|
| 1 | 721.42 (721.33–721.65) | 723.18 (723.08–723.40) | 32 (20–41) | 37 (23–48) | 29 / 29 |
| 2 | 910.91 (910.61–911.00) | 915.07 (913.87–915.53) | 28 (26–59) | 25 (23–61) | 40 / 40 |
| 5 | 1,179.44 (1,179.41–1,179.72) | 1,169.33 (1,169.33–1,169.52) | 31 (28–31) | 29 (28–30) | 61 / 61 |
| 10 | 1,557.49 (1,557.47–1,561.38) | 1,553.20 (1,550.42–1,555.79) | 34 (29–34) | 31 (31–34) | 96 / 96 |
| 20 | 2,262.13 (2,262.01–2,262.21) | 2,259.25 (2,259.23–2,259.41) | 60 (44–65) | 63 (43–66) | 166 / 166 |

One cold first-window measurement was 0.770s baseline and 0.484s refactored. One 19-tab restore-to-window measurement was 0.430s and 0.377s. Shutdown was 1.382s and 1.276s. These startup/restore/shutdown timings were single runs and should not be treated as statistically significant.

After closing one tab from the 20-tab state, PSS was 2,307.10 MiB baseline and 2,302.99 MiB refactored, about 45 and 44 MiB above the respective 20-tab medians; process count remained 166. This same-direction behavior appears in both versions and is not attributed to the refactor. No performance regression is apparent in these measurements, but immediate memory reclamation was not observed.

## Automated checks

- Baseline Rust suite: 28 passing in the prior audit.
- Refactored Rust suite after cleanup: 31 passing (`cargo test --locked`).
- UI suite after cleanup: 11 passing, 53 assertions (`bun test`).
- UI type-check and production build passed (`bun run build`, which runs `tsc --noEmit` and Vite build).
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --all-targets --locked`: completed with warnings; no lint failure. Warnings concern derivable defaults, redundant/lazy expressions, an 8-argument callback setup, repeated condition branches, and test-module placement. They were not changed because they are unrelated to the verified dead-code cleanup and could affect ordering/behavior.
- `cargo build --release --locked`: passed after cleanup.
- Harness self-check, `git diff --check`, source inventory, and UI relative-import cycle scan: passed.
- The task diff passes `git diff --check a53d36d..HEAD`. A full baseline-to-refactor whitespace scan reports 26 trailing blank lines at EOF in UI files from the earlier modularization commits (`f082143..a53d36d`); none were introduced by this task and they were left untouched.
- No dependency, lockfile, security-policy, profile-format, or production UI source changes were made.
- Tracked file count was 203 at the baseline and 266 at the refactored reference. This task adds three first-party files (the isolated harness and two audit docs) and deletes no files; the final tracked count is 269.

## Remaining risks and merge recommendation

The strict end-to-end acceptance bar is not met yet. Physical Hyprland scaling, real keyboard shortcuts, gestures, focus transitions, window controls beyond resizing, private mode, downloads, external HTTPS, permissions, privacy filtering/data clearing, import/export UI flows, multi-window behavior, and tab-switch latency remain unverified. Site-specific security behavior should be exercised against the installed WebKitGTK build before treating Lumen as suitable for unrestricted browsing.

**Recommendation: do not mark this branch fully regression-verified or merge it as such until the remaining desktop checklist is run on the user's actual Wayland session.** The matched headless tests, source cleanup, and automated checks found no refactoring-attributable regression.

## Final verification addendum — 2026-12-12

Starting branch HEAD was `6de5be353370f500288d529fbc4181dfb7faf824`; the original baseline remains `f082143ef5a3062fdb22150a6187dea0556c2c8b`. The five matched runtime/performance samples used the baseline worktree and the modularized `a53d36d99f28a555a3f8c7cd8c853d749f1428aa` worktree. The current HEAD adds only the already-verified removal of unreachable legacy GTK window helpers and an explicit import cleanup to that runtime reference. Rust/UI checks were rerun on HEAD. No feature-path regression was found.

### Newly exercised behavior

All HTTP fixtures ran on loopback under isolated temporary HOME/XDG roots and a private Sway/Wayland/D-Bus session. The normal and private browser processes were separate, and no actual user profile or active desktop window was used.

| Scenario | Baseline | Refactored | Evidence and limits |
|---|---|---|---|
| Complete download and byte integrity | PASS | PASS | Both wrote 4,194,304 bytes; SHA-256 matched the deterministic expected payload (`0b12354d…dfe5cc3`). |
| Download cancellation and partial cleanup | PASS | PASS | Cancel command stopped the 16 MiB transfer at about 200 KiB; partial file was removed. |
| Interrupted download cleanup | PASS | PASS | Truncated response left no partial destination file. |
| Missing download URL response | PASS | PASS | The local 404 route was reached; failed-row UI text/state was not inspected. |
| Tracking rule and site exception | PASS | PASS | Tracker script was blocked before the exception and requested after enabling the localhost exception. This tests the narrow built-in demonstration rule only. |
| Cookie/local-storage clearing | PASS | PASS | Both values were observed before clearing, then empty after `clearBrowsingData(all)`. |
| History clearing | PASS | PASS | Persisted history was empty immediately after the all-time clear command in the focused follow-up run. |
| Site permission setting | PASS | PASS | Setting the localhost camera permission through the command path wrote the expected site-scoped value to the isolated profile. A real camera permission prompt/device grant was not exercised. |
| Normal profile storage persistence | PASS | PASS | Cookie and local storage remained present after a normal same-profile restart. |
| Private profile isolation | PASS | PASS | With nonempty normal-profile cookie/local storage still present, a concurrent private process observed both as empty. |
| Private profile cleanup and reopen | PASS | PASS | Its temporary data root existed while open and was removed at close; a reopened private process again had empty cookie/local storage. |

The browser's download list is runtime-only. The transfer and cancellation command paths were exercised, but retry/open/show-folder actions and the populated downloads-history presentation were not driven through physical UI controls. The actual site-permission prompt path and notification/location/microphone devices also remain unverified. Open-file and show-folder actions were skipped because they invoke external desktop applications.

### Five-run performance comparison

Each independent run used a fresh private Sway and D-Bus session and isolated profile. The existing harness sampled process-tree PSS and CPU three times per tab count within each run; values below are the median of the five per-run medians, with the range across those five runs. Startup measures time to a Sway window; warm startup reopens the same one-tab profile. Session restoration measures time to the restored window and saved 19-tab state, not completion of loading all background pages. Tab switch/close numbers measure acceptance-command-to-persisted-state latency (the harness polls at 50 ms), not input-to-paint latency.

| Measurement | Baseline median (range) | Refactored median (range) |
|---|---:|---:|
| Fresh-profile startup, seconds | 0.717 (0.647–0.727) | 0.482 (0.429–0.485) |
| Warm one-tab startup, seconds | 0.431 (0.376–0.433) | 0.431 (0.378–0.432) |
| 19-tab restore-to-window, seconds | 0.431 (0.376–0.432) | 0.378 (0.376–0.430) |
| Shutdown including tracked WebKit child exit, seconds | 1.427 (1.232–1.934) | 1.487 (1.331–2.035) |
| Tab switch command-to-persist, ms | 50.73 (50.61–51.12) | 50.80 (50.63–51.08) |
| Tab close command-to-persist, ms | 50.71 (50.62–50.82) | 50.73 (50.66–50.81) |

| Tabs | Baseline PSS MiB median (range) | Refactored PSS MiB median (range) | Baseline CPU % median (range) | Refactored CPU % median (range) |
|---:|---:|---:|---:|---:|
| 1 | 629.52 (627.35–632.56) | 614.22 (527.20–631.90) | 43 (42–45) | 45 (42–46) |
| 2 | 884.13 (880.02–896.09) | 878.55 (872.05–893.17) | 27 (25–29) | 28 (25–30) |
| 5 | 1,148.98 (1,139.03–1,156.08) | 1,139.28 (1,130.03–1,158.68) | 26 (23–31) | 29 (23–32) |
| 10 | 1,523.47 (1,517.06–1,534.09) | 1,512.56 (1,509.60–1,531.97) | 28 (27–30) | 32 (25–37) |
| 20 | 2,220.07 (2,210.92–2,232.64) | 2,231.65 (2,227.22–2,244.54) | 59 (54–63) | 61 (58–68) |

After closing one tab from 20, all five runs retained 166 processes in both builds. The 19-tab PSS medians were 2,274.87 MiB (2,270.37–2,278.96) baseline and 2,267.40 MiB (2,263.95–2,277.51) refactored. Relative to each run's 20-tab PSS median, the post-close reading was higher by a median 59.45 MiB (range 39.93–61.13) baseline and 34.09 MiB (30.50–40.18) refactored. This does not indicate a refactoring regression; it also confirms WebKit process memory was not reclaimed immediately. CPU values varied and do not support a meaningful speed claim. Raw five-run JSON and logs are in `/tmp/lumen-regression-five-independent/`.

### Final automated verification on HEAD

- `cargo fmt --all -- --check`: PASS.
- `cargo test --locked`: PASS, 31 tests.
- `cargo build --release --locked`: PASS.
- `cargo clippy --all-targets --locked`: PASS with the previously recorded warnings; no new meaningful warning was introduced by this verification change.
- `bun test`: PASS, 11 tests and 53 assertions.
- `bun run build` (TypeScript check and Vite production build): PASS.
- Regression harness Python compilation, self-check, and `git diff --check`: PASS.
- Dependencies/lockfiles and security policy: unchanged.
- Visual parity: prior headless comparisons remain valid; no production UI/CSS was changed after those captures.

### Remaining verification and merge gate

| Scenario | Status |
|---|---|
| Isolated Sway startup, resize, shell panels, tabs, persistence, and five-run measurements | PASS |
| Loopback downloads, cookies/storage, tracking filter/exception, permission persistence, and private-profile isolation | PASS, with the UI/device limits above |
| Physical Hyprland window controls, fractional-scale rendering/input, focus, mouse, keyboard shortcuts, trackpad swipes/right-button drags, sidebar hover/flicker | BLOCKED |
| Actual React mouse/keyboard dispatch for all download and privacy controls | BLOCKED/PARTIAL |
| External HTTPS/TLS and real hardware permission devices | NOT VERIFIED |
| Proxy behavior | NOT APPLICABLE; feature matrix says it is not implemented |

The host is still Hyprland 0.57.2 at 2560×1440 and scale 1.25, but a browser was active on the user's physical session. I did not inject input, focus, resize, or close any host window. Sway evidence is not evidence of Hyprland or fractional-scale parity. See the manual checklist below. **Merge recommendation: conditionally ready for a local merge after the physical checklist passes; do not describe this branch as fully regression-verified before that check.** No merge, tag, or push was performed.

#### Minimal physical desktop checklist

Use [`scripts/accept-hyprland-isolated.sh`](../scripts/accept-hyprland-isolated.sh) for each build; it refuses to run while a Lumen process exists and isolates the profile. The runnable commands and result table are in [`MANUAL_HYPRLAND_ACCEPTANCE.md`](MANUAL_HYPRLAND_ACCEPTANCE.md).

1. Use the acceptance script to launch baseline and refactored builds one at a time under Hyprland at 1.25 scale; it supplies an isolated temporary profile. Use the same 1100×760 window and local fixture pages.
2. Resize, maximize, restore, minimize, close, and refocus each window. Confirm the address bar and `Ctrl+L`, `Ctrl+T`, `Ctrl+W`, and `Ctrl+K` shortcuts behave the same.
3. Move the pointer into and out of the sidebar edge repeatedly; lock, collapse, expand, and resize it. Watch for flicker, missed hover, or page-content jumps.
4. Exercise one horizontal trackpad swipe each way and right-button drags in all four directions; verify the configured action and toast match on both builds.
5. Compare screenshots of the same fixture, Settings, Privacy, Downloads, and sidebar states after animations settle. Record any difference before merging.
