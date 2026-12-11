# Lumen browser shell

The React/TypeScript shell renders browser chrome and the in-app Settings, Downloads, Privacy & Security, History, and Bookmarks pages. `BrowserBridge` separates presentation from the native Rust host.

## Run the mock

```sh
bun install --frozen-lockfile
bun run dev -- --host 127.0.0.1
```

The standalone UI uses `MockBridge` with sample tabs and workspaces. The native browser host currently exposes one workspace; mock workspaces are demonstration data.

## Build and check

```sh
bun test
bun run build
```

`RustBridge` sends typed commands through Wry IPC. The native host accepts commands only from `lumen-shell:` and validates the command schema in `src/bridge.rs` before dispatch.
