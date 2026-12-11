# Project status

Lumen is an active Linux browser prototype. The current build includes a Rust/GTK/WebKitGTK host and a React/TypeScript browser shell. Local-fixture mode is intended for development; `--profile` enables a restricted HTTPS preview.

## Implemented

- Navigation, configurable search, tab switching, pinning, named groups, searchable tabs, Find in Page, and recently closed tab recovery.
- Settings, Downloads, Privacy & Security, History, and Bookmarks in the shared in-app page panel.
- Download progress, cancellation, retry, folder selection, per-download destination prompts, and open/show-file actions.
- Appearance and accessibility preferences, editable keyboard shortcuts and gestures, named sessions, and portable settings import/export.
- Per-site permission choices, tracking-filter exceptions, site-data inspection, and time-range browsing-data cleanup.

## Known limitations

- Only one browser workspace is exposed; workspace creation and switching are not implemented.
- The tracking filter is a demonstration rule, not a maintained production list.
- Extension support, synchronization, automatic updates, and download resumption are not implemented.
- The browser is not yet approved for unrestricted general browsing. See [the engine decision](docs/adr-0001-engine.md) and [the feature matrix](docs/feature-matrix.md).

## Build checks

The Rust release build and React/TypeScript production build passed for the published source snapshot. See [CONTRIBUTING.md](CONTRIBUTING.md) for reproducible commands. Feature-specific integration evidence is intentionally not used as a claim of general security or compatibility.
