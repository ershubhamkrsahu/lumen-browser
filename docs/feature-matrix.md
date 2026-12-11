# Feature matrix

This table describes the current prototype. “Available” means the control or code path exists; it does not imply broad compatibility or independent security certification.

| Area | Available | Current boundary |
|---|---|---|
| Navigation | HTTPS preview, localhost preview, local fixtures, address/search, Back/Forward/Reload/Stop | Network navigation is restricted to `--profile`; local fixtures are the default. |
| Tabs | Create, activate, close, keyboard cycle, pin/unpin, named groups, search, restore recently closed | One browser workspace is exposed. Workspace creation/switching and full form/scroll restore are not implemented. |
| Sessions | Restore-on-start preference; save, restore, and delete named sessions | Saved sessions reopen tab metadata; downloads do not resume. |
| Downloads | Progress, cancel, retry, open file, show folder, default directory, per-download folder prompt | Transfer history is runtime-only. Unknown-length downloads cannot be integrity-checked. |
| Bookmarks and history | Persisted pages, open/remove actions, bookmark JSON and Netscape HTML import/export | Import rejects non-HTTP(S) bookmark URLs. |
| Privacy | Per-site tracking exceptions, site-data inspection/removal, time-range cleanup, per-site camera/microphone/location/notification choices | The tracker rule is a narrow demonstration filter, not a maintained list. WebKitGTK behavior depends on the distro build. |
| Appearance | System/light/dark, accent, density, text size, wallpapers, sidebar layout and sizing, home favorites/history controls | Preview is immediate in the browser chrome; websites retain their own appearance. |
| Accessibility and controls | Reduced motion, higher contrast, stronger focus outline, searchable editable shortcuts, editable four-direction gestures | Gestures support horizontal trackpad swipes and right-button drags; defaults are off. Hardware-specific behavior varies. |
| Import/export | Settings JSON; bookmarks JSON and browser bookmark HTML | Settings JSON is Lumen's portable format, not a Chrome/Firefox settings profile. |
| Private mode | Separate private-window profile and cleanup path | Needs ongoing GUI and distro-specific isolation review. |
| Engine safety | Forced WebKitGTK sandbox in profile mode, TLS rejection, typed trusted-shell IPC, permissions denied by default | Not a certification of process isolation, site isolation, update cadence, or suitability for unrestricted browsing. |

For security context, see [ADR-0001](adr-0001-engine.md). For work on the prototype, see [CONTRIBUTING.md](../CONTRIBUTING.md).
