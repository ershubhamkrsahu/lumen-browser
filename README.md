# Lumen Browser

**Lumen is an open-source Linux browser prototype built with Rust, GTK, WebKitGTK, and a React/TypeScript browser shell.** It explores tab organization, a focused settings experience, and browser controls that remain close at hand.

> **Prototype notice:** Lumen is not yet intended for unrestricted general browsing. Local fixtures are the default. The optional HTTPS preview is deliberately restricted, and its content filter is a small demonstration rule rather than a maintained tracker-protection list. Review [the security boundary](#security-and-current-limits) before using it with real browsing data.

## Features

- **Navigation:** address bar for HTTPS URLs, bare domains, and search; configurable search provider; Back, Forward, Reload, Stop, and Find in Page.
- **Tabs:** sidebar and compact layouts, pinned tabs, named tab groups, searchable tabs, recently closed tab recovery, and named sessions.
- **Browser pages:** Settings, Downloads, Privacy & Security, History, and Bookmarks open as pages in the app panel.
- **Downloads:** live progress, cancel and retry, open the finished file or its folder, choose a default folder, and ask for a destination for each download.
- **Privacy controls:** tracking-filter toggle and per-site exceptions, per-site camera/microphone/location/notification settings, site-data inspection, and time-range cleanup for history, cookies, site storage, and cache. Website permissions are denied unless allowed for a site.
- **Appearance and accessibility:** system/light/dark themes, custom accent, compact or comfortable density, text scaling, wallpaper, favorites/history visibility, reduced motion, higher contrast, and a stronger keyboard focus indicator.
- **Custom controls:** searchable and editable keyboard shortcuts, plus editable four-direction gestures for trackpad swipes and right-button drags.
- **Import and export:** bookmarks as JSON or browser bookmark HTML; portable Lumen settings as JSON.
- **Local-first profile:** bookmarks, history, preferences, tab metadata, named sessions, and recently closed tabs are stored in the local profile.

Lumen currently exposes one browser workspace. Tabs can be pinned and grouped within it; creating and switching between multiple workspaces is not implemented yet. In-progress downloads do not resume after restart.

## Why Rust?

Rust gives the browser host explicit ownership of tabs, downloads, and profile data while integrating directly with Linux desktop libraries. It also makes the command boundary between the trusted browser shell and page content visible in the code. Rust is a language choice, not a security guarantee: the WebKitGTK build, sandbox, TLS behavior, permission handling, and update path still need ongoing review.

The browser host uses GTK 3, Wry, and WebKitGTK. React and TypeScript render the toolbar, sidebar, Settings, and other browser pages. A typed bridge connects the React shell to Rust; the host accepts browser commands only from the trusted `lumen-shell:` origin.

## Build and run

### Requirements

- Linux with GTK 3 and WebKitGTK 4.1 development libraries
- Rust stable and Cargo
- [Bun](https://bun.sh/) for the React shell
- A Wayland or X11 desktop session to launch the app

Check that the native libraries are discoverable:

```sh
pkg-config --modversion gtk+-3.0 webkit2gtk-4.1
```

Build the UI and browser:

```sh
cd ui
bun install --frozen-lockfile
bun run build
cd ..
cargo build --release --locked
```

Run with local fixtures and React chrome:

```sh
./target/release/lumen-browser --local-fixtures --react-native
```

For a physical Hyprland check with a disposable profile, use the isolated acceptance launcher. It refuses to start while another Lumen process is running and keeps network navigation disabled:

```sh
./scripts/accept-hyprland-isolated.sh
```

It also accepts a release binary path for comparing another worktree. See [the manual acceptance checklist](docs/MANUAL_HYPRLAND_ACCEPTANCE.md).

Install a user-local launcher and packaged UI:

```sh
./scripts/install-user.sh
```

The install script places the binary under `~/.local/bin`, a desktop entry under `~/.local/share/applications`, and the React assets under `~/.local/share/lumen-browser/ui`.

The restricted HTTPS preview can be launched with:

```sh
./target/release/lumen-browser --profile --react-native
```

Profile mode enables only HTTPS and localhost HTTP, forces the WebKitGTK sandbox, rejects invalid TLS, and uses a profile-specific state/cache directory. Local fixtures remain the default for development. Use a disposable profile when evaluating the preview.

### React shell only

The UI can run against a mock bridge without launching WebKitGTK or touching the browser profile:

```sh
cd ui
bun install --frozen-lockfile
bun run dev -- --host 127.0.0.1
```

The standalone shell has seeded demo data; it is not a substitute for native integration checks.

## Checks

Run Rust and UI checks before opening a pull request:

```sh
cargo test --locked
cargo build --release --locked
cd ui
bun install --frozen-lockfile
bun test
bun run build
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for review and acceptance criteria.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md), the [development guide](docs/DEVELOPMENT.md), and the [contribution workflow](docs/CONTRIBUTION_WORKFLOW.md) before making changes. Report bugs and proposals through [GitHub Issues](https://github.com/ershubhamkrsahu/lumen-browser/issues), follow the [review guidelines](docs/REVIEW_GUIDELINES.md), and observe the [Code of Conduct](CODE_OF_CONDUCT.md), [security policy](SECURITY.md), and [support guidance](SUPPORT.md). **External contributors must include an accessible video demonstration with every pull request.** The verified repository owner and explicitly authorized maintainers are exempt from this video requirement; all other contribution requirements still apply to them. Screenshots are not a substitute when a video is required. See the [video submission guide](docs/VIDEO_SUBMISSION_GUIDE.md).

## Security and current limits

- The project is a prototype, not a production-ready browser recommendation.
- The content blocker is a controlled demonstration rule; it does not use a maintained filter list.
- Workspace switching, extensions, synchronization, automatic updates, and download resumption are not implemented.
- Site permission support depends on WebKitGTK and the Linux desktop environment.
- Sandbox and engine behavior vary by distro build. See [ADR-0001](docs/adr-0001-engine.md) and [SECURITY.md](SECURITY.md).

Please report security issues privately as described in [SECURITY.md](SECURITY.md), not in a public issue.

## License

Lumen is licensed under the GNU General Public License, version 3 or (at your option) any later version. See [LICENSE](LICENSE).
