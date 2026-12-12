# Development guide

Lumen Browser v0.0.5 is an early-development Linux prototype. The native application uses Rust, GTK 3, Wry, and WebKitGTK 4.1; the browser shell uses React, TypeScript, and Bun.

## Requirements

- Linux with GTK 3 and WebKitGTK 4.1 development libraries.
- Rust stable with Cargo.
- Bun (the committed UI lockfile is used with `--frozen-lockfile`).
- A Wayland or X11 desktop session for native runtime checks.
- `pkg-config` to inspect native library versions.

Check native dependencies with:

```sh
pkg-config --modversion gtk+-3.0 webkit2gtk-4.1
```

## Build and run

From the repository root:

```sh
cd ui
bun install --frozen-lockfile
bun run build
cd ..
cargo build --release --locked
./target/release/lumen-browser --local-fixtures --react-native
```

For the React shell alone, use `cd ui && bun run dev -- --host 127.0.0.1`; it uses mock data and does not exercise the native bridge. Install a user-local launcher with `./scripts/install-user.sh`. Use `./scripts/accept-hyprland-isolated.sh` for isolated physical-desktop acceptance; it uses a temporary profile and refuses to run while a Lumen process exists.

## Checks

```sh
cargo fmt --all -- --check
cargo test --locked
cargo build --release --locked
(cd ui && bun install --frozen-lockfile && bun test && bun run build)
```

Run only relevant checks for a focused change, but state exactly which checks ran and their outcomes. Do not weaken tests or describe skipped checks as passing. GUI, physical compositor/input, and device-permission checks need a suitable desktop and must be reported separately from headless checks.

## Data safety and debugging

Use the isolated acceptance launcher or a disposable profile when investigating browser state, persistence, downloads, or privacy. Never use or record personal profiles, cookies, browsing history, credentials, or downloaded personal files. Keep temporary logs and captures outside Git unless they are deliberately sanitized test fixtures.

Read [ARCHITECTURE.md](ARCHITECTURE.md), [MODULE_MAP.md](MODULE_MAP.md), and the existing regression checklist before changing native lifecycle, IPC, profile persistence, or UI state ownership. Update those documents only when the implementation or workflow they describe changes.
