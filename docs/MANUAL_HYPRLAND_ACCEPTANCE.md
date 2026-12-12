# Manual Hyprland acceptance

Run the baseline and refactored release builds one at a time on the actual Hyprland desktop. The launcher uses a disposable HOME/XDG profile, loads only a local fixture, disables network navigation, and refuses to start while any `lumen-browser` process is running. It does not use the installed desktop entry or touch the user's profile.

First build the current branch if needed:

```sh
cargo build --release --locked
```

Launch the refactored build:

```sh
./scripts/accept-hyprland-isolated.sh
```

To compare the baseline, pass its release binary (build that worktree first if needed):

```sh
./scripts/accept-hyprland-isolated.sh /tmp/lumen-audit-baseline-f082143/target/release/lumen-browser
```

Close each test window normally before starting the other build. The launcher removes the temporary profile after the browser exits. It prints the temporary path while the test is running; that directory contains the isolated log and optional GTK/WebKit layout probe.

## Checklist

Use the same 1100×760 window, fixture page, theme, and sidebar preferences for both builds. Record PASS/FAIL and any visible difference.

| Check | Result / notes |
|---|---|
| Window appears, focuses, resizes, maximizes/restores, minimizes, and closes normally | |
| Address focus and `Ctrl+L`, `Ctrl+T`, `Ctrl+W`, `Ctrl+K` behave the same | |
| Sidebar lock, collapse, expand, resize, and repeated pointer enter/leave work without flicker or content jumps | |
| Trackpad left/right swipe and right-button drag in all four directions match the configured actions and confirmation toast | |
| Screenshots of fixture, Settings, Privacy, Downloads, and sidebar states show no meaningful layout/style difference | |

For screenshots, capture each build after animations settle with `grim`. The check covers physical compositor/input behavior; it does not expand network, security, permission-device, or download-service testing.

Report the results and any reproduction steps before the final merge checks. Do not merge as fully accepted if a check fails or remains unrun.
