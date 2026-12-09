# Lumen Browser

Lumen is a Rust Linux browser prototype investigating Helium-like tab behavior with a small, measured shell. It is intentionally restricted to controlled local fixtures until the embedded-engine security review is complete.

## Build and run

Requires Rust stable, GTK/WebKit development libraries, and a Wayland or X11 session. The intended commands are:

```sh
cargo build --release
cargo run --release
cargo test
```

The current managed environment has neither Rust nor WebKitGTK installed, so these commands are recorded but not yet executable there.

## Benchmark

`bench/pss.sh` measures browser-run PSS from `/proc/$pid/smaps_rollup`; it records missing/inaccessible samples rather than treating them as zero. The harness is a scaffold until the Rust binary and fixture runner are available.

## Security boundary

The current Wry/WebKitGTK prototype is not approved for general browsing: WebKitGTK's process/sandbox/site-isolation properties must be verified for the exact distro build. No certificate override, `--no-sandbox`, or single-process shortcut is used. See `docs/adr-0001-engine.md`.
