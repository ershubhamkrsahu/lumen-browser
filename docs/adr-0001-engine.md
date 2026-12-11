# ADR-0001: Browser engine boundary

**Status:** Accepted for a controlled Linux prototype; not approved for unrestricted general browsing.

## Decision

Use Wry with WebKitGTK for the first Linux implementation. GTK hosts the desktop window and browser controls; the Rust host owns navigation policy, tab lifecycle, profile state, and the trusted-shell command bridge. React/TypeScript renders the browser chrome.

## Rationale

This stack integrates with GTK and WebKitGTK already available in the target Linux ecosystem and keeps browser state and native resource ownership in Rust. It supports the prototype without bundling a separate browser engine distribution.

## Security boundary

Local fixtures are the default. Profile mode enables only HTTPS and localhost HTTP, forces the WebKitGTK sandbox, rejects invalid TLS, and denies permissions unless the user allows them for a site. The trusted React shell uses the `lumen-shell:` protocol; ordinary page IPC is not accepted as browser commands.

These controls do not establish equivalence with another engine's process isolation, site isolation, patch cadence, or sandbox behavior. The exact distro WebKitGTK build and runtime helpers must be reviewed. The content filter is a demonstration rule, not a maintained production list. Until engine isolation, updates, and site compatibility are independently validated, Lumen remains a prototype.

## Revisit when

- Target distro versions and WebKitGTK update channels are documented.
- Sandbox, renderer separation, TLS, permissions, download paths, and page-to-shell IPC have reproducible tests for supported distro builds.
- A maintained content-filter data source and update mechanism exist, if broad tracker protection is claimed.
- Packaging and updates can deliver security fixes promptly.
