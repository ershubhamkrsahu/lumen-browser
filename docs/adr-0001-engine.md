# ADR-0001: engine boundary for the first slice

Status: accepted for controlled fixtures; rejected for general browsing pending verification.

Helium embeds Chromium and inherits Chromium's multi-process sandbox, site isolation, certificate validation, and update channel. The first Rust slice uses Wry/WebKitGTK because it is a small Rust integration and is available in the target Linux ecosystem. That choice does not prove equivalent isolation: the exact WebKitGTK build, sandbox helper, renderer separation, and update cadence must be checked at runtime and against distro documentation.

CEF is the alternative worth evaluating next. It offers Chromium compatibility and stronger embedding control, but its Rust bindings and distribution of matching CEF binaries make security-update delivery and reproducible packaging more complex. A general-browsing milestone requires evidence for sandboxing, site isolation, TLS validation, permissions, and timely engine updates. Until then Lumen accepts only `lumen://` fixtures.

Evidence: [Wry Linux platform notes](https://github.com/tauri-apps/wry/blob/dev/README.md), [CEF sandbox setup](https://github.com/chromiumembedded/cef/blob/master/docs/sandbox_setup.md), [CEF Linux build/update notes](https://github.com/chromiumembedded/cef/blob/master/docs/chromium_update.md).
