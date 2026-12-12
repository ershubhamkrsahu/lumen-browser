# Refactoring log

## Baseline and recovery point

- Refactoring branch: `refactor/architectural-modularization`.
- Baseline HEAD: `f082143 chore: checkpoint working tree before architectural refactor`.
- `feat/lumen-browser` points to the same checkpoint. `pre-refactor-46471a7` preserves the earlier base. The working tree was clean before this audit.
- The checkpoint includes the existing uncommitted UI, Rust, and project-documentation changes from the preceding work. Treat it as user work and preserve it.
- No Git remote is configured in this checkout. Do not push, merge, or publish this branch.
- No application source changes have been made during the audit.

## Baseline checks

| Check | Result |
| --- | --- |
| `cargo test --locked` | Pass: 28 tests (3 library, 12 binary, 13 integration). |
| `cargo build --release --locked` | Pass. |
| `cargo fmt --all -- --check` | Pass. |
| `cd ui && bun test` | Pass: 11 tests, 53 assertions. |
| `cd ui && bun run build` | Pass: TypeScript check and Vite production build. |
| Lint | Not configured. |
| Interactive Wayland acceptance scripts | Not run: an installed Lumen process was already running in the user's active desktop session. |

The browser was not launched or visually captured during baseline or final verification so the existing desktop session would not be disturbed. Existing automated coverage and its limits are listed in `REGRESSION_CHECKLIST.md`.

## Audit findings

- `src/main.rs`: 7,375 lines at baseline; now 184 lines, holding shared GTK state and the process entry. Feature implementations now live in focused sibling modules.
- `src/home.rs`: 1,055 lines; one embedded document template kept intact to preserve markup, CSS, JavaScript and interpolation behavior.
- Other largest cohesive Rust modules: `react_chrome.rs` (798; GTK handles, callbacks and reveal timers), `webview.rs` (652; Wry/WebKit callback captures and lifetimes), `download_manager.rs` (587), and `lifecycle.rs` (522).
- `ui/src/App.tsx`: 7 lines; preserves the named `BrowserShell` export and stylesheet entry order.
- Largest UI component: `SettingsChrome.tsx` (669), whose Settings state/effects stay within one workspace. `PagePanel.tsx` is 358 lines.
- Baseline sizes and the current source organization are recorded in `MODULE_MAP.md`.
- Dependencies are Rust GTK 3, Tao, Wry/WebKitGTK, serde and base64; the UI uses React/Vite/Bun. No new dependencies are planned.
- Current boundary details, module mapping and migration order are in `ARCHITECTURE.md` and `MODULE_MAP.md`.

## Completed batches

| Commit | Scope | Verification |
| --- | --- | --- |
| `f5dfc6e` | Audit documentation and migration plan | `git diff --cached --check`. |
| `4148685` | Split pure profile/session/address/download policy from `lib.rs`, keeping crate-root re-exports | `cargo test --locked` (28 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `58cc845` | Move opt-in viewport/benchmark/HTTPS/live-state callbacks into `instrumentation.rs` | `cargo test --locked` (28 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `f05ee87` | Move the internal home document and rendering helpers into `home.rs` | `cargo test --locked` (29 pass, including escaping characterization), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `3844320` | Move download destination policy, transfer callbacks, and GTK download actions into `download_manager.rs` | `cargo test --locked` (29 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `c7914f2` | Move the content WebView builder and page callbacks into `webview.rs` | `cargo test --locked` (29 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `14492e1` | Separate trusted shell WebView/command routing, preference effects, and state snapshot into focused modules | `cargo test --locked` (29 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `3487dbf` | Move the GTK React chrome layout and pointer/focus wiring into `react_chrome.rs` | `cargo test --locked` (29 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `017cf27` | Move site permissions, privacy filtering, and site-data controls into `privacy.rs` | `cargo test --locked` (30 pass, including site-key characterization), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `3565d55` | Move tab creation/restoration, activation, discard/close, pin/group and tab access helpers into `tabs.rs` | `cargo test --locked` (30 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `095bbf2` | Move GTK settings and About page construction and actions into `settings_page.rs` | `cargo test --locked` (30 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `cf4e323` | Move bookmarks/history windows, navigation policy/address action, and session serialization I/O into focused modules | `cargo test --locked` (31 pass, including navigation-policy characterization), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `0db6103` | Split internal-page CSS into shared shell, Settings, and page-surface files, retaining exact order and declarations | `cd ui && bun test` (11 pass, 53 assertions), `bun run build` (TypeScript and Vite pass); byte-for-byte CSS reconstruction check. |
| `496043e` | Move tab item/menu state and command/download overlays into browser feature modules | `cd ui && bun test` (11 pass, 53 assertions), `bun run build` (TypeScript and Vite pass), `git diff --check`. |
| `1a1540f` | Move bookmark, closed-tab, named-session and browser gesture actions into `session_actions.rs` | `cargo test --locked` (31 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `1edcc20` | Move native menu, keyboard shortcut, tab search and page find handlers into `chrome_actions.rs` | `cargo test --locked` (31 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `aa4b4ff` | Split Settings workspace, shared Settings controls/data, search-provider rendering, shell styling and internal-page shell into feature modules | `cd ui && bun run build` (TypeScript and Vite pass), `bun test` (11 pass, 53 assertions), `git diff --check`. |
| `89b71c0` | Extract Downloads, History, Bookmarks and Privacy content from `App.tsx` into `PagePanel.tsx` | `cd ui && bun run build` (TypeScript and Vite pass), `bun test` (11 pass, 53 assertions), `git diff --check`. |
| `f8cd570` | Move browser root, sidebar and toolbar components into browser feature modules; preserve `App.tsx` named export and CSS entry order | `cd ui && bun run build` (TypeScript and Vite pass), `bun test` (11 pass, 53 assertions), `git diff --check`. |
| `8ab4bd1` | Split browser chrome stylesheet by original sections and retain exact declaration order | `cd ui && bun run build` (TypeScript and Vite pass), `bun test` (11 pass, 53 assertions), byte-for-byte CSS reconstruction check. |
| `238ffef` | Move wallpaper validation, storage, selection and reload behavior into `wallpaper.rs`; keep site zoom lookup with navigation | `cargo test --locked` (31 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `aa3fc8a` | Move page-panel visibility, shell state broadcasts and loading overlay actions into `shell_panel.rs` | `cargo test --locked` (31 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `570170d` | Move GTK/WebKit startup, restoration, event-loop and shutdown body into `lifecycle.rs` with unchanged root entry | `cargo test --locked` (31 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| `9f19395` | Move native chrome helpers and hover geometry/tests into focused modules; move startup argument/setup helpers into lifecycle | `cargo test --locked` (31 pass), `cargo build --release --locked`, `cargo fmt --all -- --check`. |
| Pending | Split shared UI controls, Settings, internal-page and browser-chrome CSS into section files while retaining the original declaration order | `cd ui && bun test` (11 pass, 53 assertions), `bun run build`, byte-for-byte reconstruction of all three original CSS sources. |

## Resume instructions

Start from the current HEAD and clean working tree. Finish the current stylesheet section batch, then rerun all final Rust and UI checks and review the committed source tree against `ARCHITECTURE.md` and `MODULE_MAP.md`. Generated `ui/dist/index.html` is restored after builds; generated asset files are not part of this source refactor. Preserve local-only changes and do not publish this branch.

## Known pre-existing verification gaps

- GTK interaction, WebKit rendering, window behavior, and screenshots have not been checked in an isolated desktop session.
- No lint task is defined.
- Existing automated tests cover selected model, bridge, hover-band, address, and shared-control behavior; many listed feature interactions rely on manual/installed-app checks.


## Final verification

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass. |
| `cargo test --locked` | Pass: 31 tests (3 library, 15 binary, 13 integration), including the new HTML escaping, navigation-policy and site-key characterization checks. |
| `cargo build --release --locked` | Pass. |
| `cd ui && bun test` | Pass: 11 tests, 53 assertions. |
| `cd ui && bun run build` | Pass: TypeScript and Vite production build. Generated `ui/dist/index.html` was restored; generated assets are not included. |
| CSS source reconstruction | Pass: browser chrome 30,774 bytes, internal pages 33,392 bytes, shared controls 17,221 bytes reconstructed exactly. |
| Interactive GTK/WebKit and visual comparison | Not run; no isolated desktop session was available. |
| Runtime performance comparison | Not measured; no controlled before/after desktop run was available. |
| Lint | Not available; no lint task is configured. |
