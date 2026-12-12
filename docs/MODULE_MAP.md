# Module map and extraction plan

## Baseline source layout at `f082143`

```text
src/
  main.rs             7,375 lines; app state, startup, GTK chrome, WebKit views,
                      tabs, shell IPC, pages, downloads, home HTML, privacy,
                      persistence calls, and instrumentation
  lib.rs                633 lines; profile/session types, policies, address,
                      serialization, atomic persistence and tests
  bridge.rs             222 lines; shell command schema/parser
  layout_probe.rs        68 lines; GTK/WebKit layout probe
ui/src/
  App.tsx             2,140 lines; root shell, chrome, Settings, page panels,
                      tab/search/command overlays and component state
  styles.css          1,577 lines; browser chrome and responsive rules
  pages.css           1,695 lines; Settings and internal page rules
  ui/ui.css             807 lines; shared controls
  types.ts              137 lines; browser state, command and bridge contracts
tests/session.rs        247 lines; profile/session/address/tab characterization
ui/tests/               control accessibility, address and tab-menu behavior
```

## Current source layout

```text
src/
  main.rs                 shared Browser/Tab state, GTK handles, process entry
  lifecycle.rs            startup, restored session, signals, runtime setup/shutdown
  native_chrome.rs        GTK styling, native buttons, toolbar height, pointer trace
  chrome_geometry.rs      pointer hover geometry and characterization tests
  tabs.rs                 tab create/restore/activate/discard/close/group/focus
  chrome_actions.rs       native menu, shortcuts, tab search and page find
  session_actions.rs      bookmarks, closed tabs, named sessions and gestures
  navigation.rs           address navigation, allow policy and site zoom lookup
  persistence.rs          profile state path and serialization I/O
  shell_bridge.rs         trusted shell view and command routing
  shell_panel.rs          page visibility, shell broadcasts and loading state
  shell_state.rs          BrowserState snapshot construction
  webview.rs              content WebView construction and callbacks
  react_chrome.rs         GTK layout and React chrome integration
  download_manager.rs     download policy, transfer callbacks and GTK UI
  privacy.rs              site permissions, filter and site-data actions
  wallpaper.rs            wallpaper validation, paths and file actions
  settings_page.rs        native Settings/About window
  library_pages.rs        history/bookmark panels and legacy windows
  home.rs                 embedded home document and render helpers
  instrumentation.rs      opt-in acceptance and benchmark callbacks
  preference_commands.rs  preference validation, persistence and UI effects
  bridge.rs               command schema/parser
  layout_probe.rs         GTK/WebKit layout probe
  lib.rs                  stable public re-exports of pure-Rust models
  preferences.rs          persisted preference definitions/defaults
  profile.rs              profile data and atomic persistence primitives
  session.rs              session state and tab policy
  address.rs              address and search normalization
  downloads.rs            download policy data and errors

ui/src/
  App.tsx                 named BrowserShell export and CSS entry order
  features/browser/       shell root, sidebar, toolbar, tabs, overlays and helpers
  features/pages/         shared internal page shell, page panel and empty state
  features/settings/      Settings workspace, data and local controls
  ui/                     shared controls, design tokens and control styles
  styles.css              ordered browser-chrome CSS imports
  pages.css               ordered internal-page CSS imports
```

## Responsibility map

| Responsibility | Owner | Boundary to preserve |
| --- | --- | --- |
| GTK-thread `Browser`/`Tab` ownership and root entry | `src/main.rs` | Shared GTK/WebKit handles remain on the event-loop thread and behind the existing `Rc<RefCell<_>>` ownership. |
| Startup, restored session, runtime flags, signals and shutdown | `src/lifecycle.rs` | Initialization sequence, env gates, startup URL, session migration, signal registration and cleanup order. |
| Native GTK styles and chrome controls | `src/native_chrome.rs` | Theme preference, CSS injection, icon button labels, toolbar height and pointer tracing. |
| Pointer hover geometry | `src/chrome_geometry.rs` | Existing sidebar/toolbar priority rules and characterization tests. |
| Tab lifecycle and access helpers | `src/tabs.rs` | GTK visibility, session updates, persistence, shell notification, focus scheduling and reclaim order. |
| Native menus, shortcuts, tab search and find | `src/chrome_actions.rs` | Key matching, focus, search results, signal callbacks and WebKit find-controller lifetime. |
| Bookmark, closed-tab, named-session and gesture actions | `src/session_actions.rs` | Existing profile writes, tab/session mutation order, gesture mapping and token generation. |
| Address navigation and allow policy | `src/navigation.rs` | Status messages, internal URLs, fixture-root restriction, network env gates and focus order. |
| Profile state file I/O | `src/persistence.rs` | Paths, JSON format, atomic writes and ignored filesystem errors. |
| Trusted shell view and command routing | `src/shell_bridge.rs` | Shell origin validation and command set remain separate from content IPC. |
| Page panel visibility and BrowserState notifications | `src/shell_panel.rs`, `src/shell_state.rs` | WebView visibility, return-tab handling, serialized keys, progress and notify order. |
| Content WebView and callbacks | `src/webview.rs` | WebKit settings, navigation policy, permission callbacks, page IPC subset and signal lifetimes. |
| GTK host layout for React shell | `src/react_chrome.rs` | GTK object captures, main-thread timers, focus and pointer reveal registration order. |
| Downloads | `src/download_manager.rs` | Naming, no-overwrite behavior, partial-file handling, progress, callbacks and legacy window. |
| Privacy and site permissions | `src/privacy.rs` | Existing filtering, permission defaults, data-clear ranges and site identity behavior. |
| Wallpaper files and assets | `src/wallpaper.rs` | Asset roots, safe names, MIME types, sorting, copy/delete and home reload behavior. |
| Native Settings/About window | `src/settings_page.rs` | Existing controls, search, persistence, zoom/theme changes and window lifetime. |
| React shell entry | `ui/src/App.tsx` | Existing named export and ordered CSS imports stay available to `main.tsx`. |
| React browser chrome | `ui/src/features/browser/` | State/effects, keys, focus, event handlers, props and DOM stay with component identities. |
| React internal pages | `ui/src/features/pages/` | Page-local state, filters, clear-data modal, file inputs and DOM stay in the same components. |
| React Settings | `ui/src/features/settings/` | Settings state/effects, recording, imports/exports and dispatches stay in the workspace. |

## CSS order and section ownership

The `App.tsx` entry order remains tokens, shared UI controls, browser chrome, then internal pages.

- `ui/src/ui/ui.css` imports `core-controls.css`, `selection-controls.css`, then `overlays.css`.
- `ui/src/styles.css` imports `shell.css`, `toolbar.css`, `native-chrome.css`, `chrome-settings.css`, `palette.css`, `motion-preferences.css`, then `theme-overrides.css`.
- `ui/src/pages.css` imports `internal-pages.css`, the Settings style entry, downloads, history, bookmarks, then privacy/responsive styles. The Settings entry imports layout, controls, home, and search/preview sections.

All these source sections were reconstructed byte-for-byte against their pre-split versions. The browser-chrome stylesheet was 30,774 bytes, internal-page styles were 33,392 bytes, and shared control styles were 17,221 bytes at the baseline.

## Dependency and state boundaries

- GTK, Tao and WebKitGTK objects stay on the GTK event-loop thread. `Browser` remains root-owned because sibling feature modules share its GTK handles and state.
- `SessionState` and `PersistentData` are the serialized profile boundary. Public crate-root exports in `lib.rs` remain stable.
- Shell and content WebViews retain separate origin and IPC handlers. The content handler must not gain trusted-shell commands.
- React state remains in the existing root or feature component. Component extraction must preserve identity, keys, effects, focus and DOM.
- CSS imports stay in source order. Split files are contiguous original sections, with no changed declaration.
- No new dependency, stored format, public API, security rule or feature behavior is introduced.

## Largest cohesive files retained

- `src/home.rs` (1,055 lines): one embedded HTML/CSS/JS document with shared interpolation and escaping; further string splitting adds formatting and escaping risk without reducing coupling.
- `src/react_chrome.rs` (798 lines): GTK handles, pointer sensors and callbacks share captures, main-thread timers and ordering.
- `src/webview.rs` (652 lines): Wry/WebKit builder setup and callbacks share native object captures and lifetimes.
- `ui/src/features/settings/SettingsChrome.tsx` (669 lines): one stateful Settings workspace; moving its hooks between components would change state/effect ownership.

## Verification limits

The automated Rust/UI checks are recorded in `REFACTORING_LOG.md`. Interactive Wayland/WebKit smoke checks and visual comparison were not performed because the user desktop already had Lumen running during baseline; see `REGRESSION_CHECKLIST.md`.
