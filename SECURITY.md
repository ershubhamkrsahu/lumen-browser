# Security policy

Lumen is a Linux browser prototype. It is not yet approved for unrestricted general browsing. The WebKitGTK sandbox and process isolation vary by distro build, and the current content filter is a demonstration rule rather than a maintained protection list.

## Reporting a vulnerability

Please do not post exploitable details in a public issue or pull request. Use the repository's [GitHub private vulnerability reporting](https://github.com/ershubhamkrsahu/lumen-browser/security/advisories/new), which is enabled. If it becomes unavailable, contact the verified repository owner, [@ershubhamkrsahu](https://github.com/ershubhamkrsahu), through GitHub and ask for a private channel before sending sensitive details. Do not assume an unverified email address or publish a proof of concept. Include the affected commit/version, environment, reproduction steps, and impact only through a private channel.

## Scope

Security-sensitive areas include navigation policy, TLS validation, WebKitGTK sandbox setup, renderer/process behavior, page-to-shell IPC, file access, downloads, profile isolation, and site permissions. Changes to these areas require focused tests or reproducible evidence and maintainer review.

No formal response-time guarantee or supported-version window is currently published. Lumen is an early-development prototype; security reports are evaluated against the current source and affected release.
