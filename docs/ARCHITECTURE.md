# Architecture

## Current system

Lumen is a single-process Linux desktop browser. Tao owns the native window and event loop. GTK supplies the widget tree, and Wry creates WebKitGTK views for page content and the React browser shell. `src/main.rs` defines the shared GTK-thread `Browser`, `Tab`, and UI handle state and delegates process startup to `src/lifecycle.rs`. Native chrome styling and pointer geometry live in `native_chrome.rs` and `chrome_geometry.rs`. Navigation, session/tab actions, downloads, privacy, wallpapers, page-panel state and persistence each have focused sibling modules. `src/lib.rs` re-exports serializable preferences and session/profile models, persistence helpers, and address normalization from pure-Rust modules. `src/bridge.rs` parses typed commands from the trusted shell origin. `src/instrumentation.rs` contains opt-in viewport, benchmark, HTTPS, and live-state acceptance callbacks; `src/layout_probe.rs` contains the GTK/WebKit geometry probe.

The pure Rust profile logic is split into `preferences.rs`, `profile.rs`, `session.rs`, `address.rs`, and `downloads.rs`. `lib.rs` retains the public crate-root exports and URL constants, so existing callers and integration tests keep their names. These modules do not depend on GTK or Wry.

`src/home.rs` owns the internal home document and its rendering helpers. The document remains a single embedded template so its existing markup, CSS, JavaScript, and interpolations stay together.

`src/download_manager.rs` owns download naming and destination policy, transfer callbacks, and the legacy GTK download window. The app keeps download records in `Browser` because it is also the source for React state snapshots.

`src/webview.rs` constructs content WebKitGTK views and registers their callbacks, including the page-specific IPC subset. The builder and registrations stay together because they share captured GTK/WebKit objects and callback lifetimes.

`src/shell_bridge.rs` owns the trusted React shell WebView and `BrowserCommand` routing. `src/preference_commands.rs` applies the existing setting validation, persistence, and immediate UI effects. `src/shell_state.rs` builds the serialized `BrowserState` snapshot. `src/bridge.rs` remains the wire schema/parser; the content WebView's restricted handler remains in `webview.rs`.

`src/react_chrome.rs` owns the GTK layout and pointer/focus wiring around the toolbar, sidebar, Settings view, and page content. Its shared timeout and event callbacks retain the current GTK object captures.

`src/privacy.rs` owns active-site identification, site permissions, the existing WebKitGTK filter integration, site-data inspection, and history/site-data clearing. Permission grants continue to flow through the current trusted command and persisted site-permission list.

The React shell is mounted from `ui/src/main.tsx`. `ui/src/App.tsx` preserves the named `BrowserShell` export and ordered CSS entry imports. Browser shell, sidebar, toolbar, tab items, overlays, Settings, shared page shell, and page content live in `ui/src/features/`. `BrowserBridge` has a native implementation and a mock implementation. The native host serializes `BrowserState` snapshots into the shell WebViews; React sends `BrowserCommand` messages through Wry IPC. Rust checks the `lumen-shell:` origin and parses the command schema before dispatch. Page WebViews have a separate IPC handler with a restricted command subset.

Styling remains global and is loaded in this order from `App.tsx`: design tokens, shared UI controls, browser chrome, then internal pages. Each stylesheet entry imports its feature sections in the exact original order; split sections reconstruct the pre-refactor files byte-for-byte. Shared React controls and their styles live in `ui/src/ui/`.

## State and lifecycle boundaries

- GTK, Tao, and WebKitGTK objects live on the GTK event-loop thread. `Rc<RefCell<Browser>>` is the current owner passed into callbacks. Some test and benchmark callbacks use `Arc<Mutex<_>>` to collect callback results; this is not general browser state.
- `Browser` owns live tab views and widgets as well as session metadata, preferences, downloads, and shell/page presentation state. `SessionState` and `PersistentData` are the serializable profile boundary.
- Tab creation, activation, discard, and close operations update both live browser objects and session metadata. GTK visibility, focus, progress, React snapshots, and persistence are side effects of those operations; module extraction must preserve their order.
- WebKitGTK callbacks capture `Rc` clones and can synchronously trigger GTK signals. Several existing paths deliberately end `RefCell` borrows before calling GTK or notifying React. Preserve these borrow scopes and callback lifetimes.
- Settings are persisted through the existing `PersistentData` JSON profile. Field names, serde defaults, paths, and atomic-save behavior are compatibility contracts.
- Wry shell views use the `lumen-shell:` custom protocol for bundled UI assets and IPC. Content views use a distinct setup and navigation policy. Do not merge their handlers or widen their trust boundary during refactoring.

## Current source organization

```text
src/
├── main.rs                 # shared Browser/Tab GTK state and process entry
├── lifecycle.rs            # GTK/Tao startup, restored session, signals and shutdown
├── native_chrome.rs        # GTK style, icon buttons, toolbar height and pointer trace
├── chrome_geometry.rs      # hover-band classification and characterization tests
├── tabs.rs                 # tab create/restore/activate/discard/close/group/focus
├── chrome_actions.rs       # native menu, shortcuts, tab search and page find
├── session_actions.rs      # bookmark/session/gesture actions
├── navigation.rs           # address navigation, allow policy and site zoom lookup
├── persistence.rs          # persisted browser profile file read/write boundary
├── shell_bridge.rs         # trusted React shell and typed command routing
├── shell_panel.rs          # page visibility, state broadcast and loading helpers
├── shell_state.rs          # BrowserState snapshot construction
├── webview.rs              # content WebView construction and callbacks
├── react_chrome.rs         # GTK layout and React chrome integration
├── download_manager.rs     # download transfer and GTK presentation
├── privacy.rs              # permissions, filtering and site-data controls
├── wallpaper.rs            # wallpaper validation, paths and file actions
├── settings_page.rs        # native Settings/About page
├── library_pages.rs        # history/bookmark panel and legacy window actions
├── instrumentation.rs      # opt-in acceptance and benchmark callbacks
├── bridge.rs               # command schema and parser
├── layout_probe.rs         # GTK/WebKit layout probe
└── lib.rs                  # stable public re-exports of pure-Rust models

ui/src/
├── App.tsx                 # named shell export and ordered global CSS entries
├── features/browser/       # root, toolbar, sidebar, tabs, overlays and shared style
├── features/pages/         # internal page header, page panel and empty state
├── features/settings/      # Settings workspace, data and local controls
├── styles.css              # browser chrome feature CSS import chain
├── pages.css               # internal page feature CSS import chain
└── ui/                     # shared React primitives, tokens and control styles
```

`Browser` remains root-owned because its GTK/WebKit handles are shared by feature modules. Child modules expose only the `pub(super)` operations needed at these sibling boundaries. The larger `home.rs`, `react_chrome.rs`, and `webview.rs` remain cohesive where templates and callback lifetimes are tightly coupled; `SettingsChrome.tsx` retains its stateful Settings workspace component. No new dependency or public contract is introduced.

## Dependency direction

```text
GTK/Tao lifecycle
        │
        ├── browser state and feature handlers ─── profile model / persistence
        │                  │
        │                  ├── content WebView and page callbacks
        │                  └── trusted shell IPC ─── BrowserCommand
        │                                           ▲
        └── WebKitGTK / Wry views                  │
                                                    │
React shell ─── BrowserBridge ─────────────────────┘
```

The model does not depend on GTK, Wry, or React. Bridge DTOs remain a wire boundary. View modules may depend on app state and feature actions, but persistence/model modules do not depend on UI modules. No new runtime or development dependency is planned.

## Migration rules

1. Move one cohesive responsibility per commit, keeping implementations mechanical.
2. Keep public root exports, command names and payloads, persisted JSON, asset URLs, callback registration order, and CSS import order stable.
3. Use the current baseline and the checklist in `REGRESSION_CHECKLIST.md` after every meaningful extraction.
4. Keep a known bug or awkward behavior unchanged; record it in the refactoring log instead of fixing it.
5. Do not publish or merge this branch without explicit user approval.

## Development and feature boundaries

Use the existing workflow in `README.md` and `CONTRIBUTING.md`: `cargo fmt --all -- --check`, `cargo test --locked`, `cargo build --release --locked`, then `cd ui && bun test` and `bun run build`. GTK/WebKit interactive checks require a desktop session and are listed in `REGRESSION_CHECKLIST.md`.

When extending the browser, keep GTK/WebKit handles in the root-owned `Browser` state and put actions in the feature module that owns their side effects. Keep profile serialization in the pure model/persistence boundary. React surfaces belong under `ui/src/features/`; shell commands continue through the existing typed `BrowserBridge` contract. Add feature styling to the relevant existing stylesheet chain and preserve its order. Shared primitives remain in `ui/src/ui/`.
