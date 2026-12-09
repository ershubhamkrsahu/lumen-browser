# Helium comparison matrix

Pinned comparison: Helium 0.22.7.1 / Chromium 158.0.8127.107.

| Area | Acceptance test | Lumen status | Provenance |
|---|---|---|---|
| Local navigation | Launch fixture and activate pointer/keyboard controls | partial: release binary builds; runtime blocked by helper path in user sysroot | `README.md`, launch log |
| Tabs | Create, switch, close without losing last tab | partial: session model tests pass; UI wiring is incomplete | `tests/session.rs` |
| Session restore | Save/restore URL, scroll, unsaved form state | partial: serialization test passes; startup restore pending | `tests/session.rs` |
| Back/forward/reload | Navigate two controlled pages and exercise each control | pending | — |
| Privacy defaults | Verify third-party storage/cookie and permission defaults | pending | — |
| Content blocking | Verify known tracker fixture is blocked | unsupported in first slice | — |
| Inactive tab reclamation | Compare ordinary background versus forced discarded tab | pending; Helium runtime probe blocked by sandboxed headless launch | — |
| Security | Invalid TLS, cross-origin fixture, denied permission, sandbox status | pending; general browsing is disabled until engine review | ADR-0001 |
