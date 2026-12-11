# Security policy

Lumen is a Linux browser prototype. It is not yet approved for unrestricted general browsing. The WebKitGTK sandbox and process isolation vary by distro build, and the current content filter is a demonstration rule rather than a maintained protection list.

## Reporting a vulnerability

Please do not post exploitable details in a public issue. Use GitHub's private vulnerability reporting for this repository (Security → Report a vulnerability). Include the affected commit or version, environment, steps to reproduce, and impact. The maintainers will coordinate a fix and disclosure.

If private vulnerability reporting is unavailable, contact the repository owner through GitHub before sharing technical details publicly.

## Scope

Security-sensitive areas include navigation policy, TLS validation, WebKitGTK sandbox setup, renderer/process behavior, page-to-shell IPC, file access, downloads, profile isolation, and site permissions. Changes to these areas require focused tests or reproducible evidence and maintainer review.
