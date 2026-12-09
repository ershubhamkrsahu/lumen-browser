# Lumen React shell

This is the presentation layer for Lumen. It is independently runnable with a
typed `MockBridge`, while the `RustBridge` uses Wry's `window.ipc` transport
when the page is loaded from the trusted `lumen-shell:` origin. Rust remains
authoritative for engine state, tabs, navigation, permissions, persistence,
and downloads; React owns chrome presentation and transient overlays.

## Run the mock shell

```sh
cd ui
npm install
npm run dev -- --host 127.0.0.1
```

Open the printed local URL. The mock includes six tabs, two workspaces, a
sleeping tab, audio and unread states, an active download, and unavailable
engine metrics. `Ctrl/Cmd+L`, `Ctrl/Cmd+K`, `Ctrl/Cmd+T`, and `Ctrl/Cmd+W` work
in the mock. `npm run build` produces the offline static shell in `ui/dist`.

Codux-compatible board entry points are in `ui/codux/`. They inject the same
mock bridge and do not create or touch a browser profile.

## Native bridge contract

The Rust host will load the built shell only from the trusted `lumen-shell:`
origin. Commands are JSON envelopes of the form
`{"kind":"browser-command","command":{"type":"navigate",...}}`.
The bridge is deliberately replaceable: a future Tauri transport can implement
the same `BrowserBridge` interface without changing components.
