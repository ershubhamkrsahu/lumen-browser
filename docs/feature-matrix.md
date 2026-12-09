# Helium comparison matrix

Pinned comparison: Helium 0.22.7.1 / Chromium 158.0.8127.107.

| Area | Acceptance test | Lumen status | Provenance |
|---|---|---|---|
| Local navigation | Launch fixture and activate native chrome/page input | verified in release smoke test; GUI actions still need recorded manual run | `src/main.rs`, `fixtures/page-a.html` |
| Tabs | Create, switch, close without losing last tab; preserve live page state | verified for controlled A/B fixture through running production UI; close/final-tab model coverage passes | `src/main.rs`, `tests/session.rs`, `LUMEN_ACCEPTANCE=live-state` |
| Session restore | Save/restore URL, scroll, unsaved form state | partial: atomic URL/title metadata and active-first lazy startup restore; scroll/form restoration pending | `src/lib.rs`, `src/main.rs` |
| Back/forward/reload | Navigate two controlled pages and exercise each control | partial: engine-backed actions wired; recorded GUI acceptance pending | `src/main.rs` |
| Privacy defaults | Verify third-party storage/cookie and permission defaults | pending | — |
| Content blocking | Verify known tracker fixture is blocked | unsupported in first slice | — |
| Inactive tab reclamation | Compare ordinary background versus forced discarded tab | partial: explicit discard saved 31.496 MiB median but added 306.895 ms return-to-input latency; auto cap is opt-in and not matched for ten completed pages | `src/main.rs`, `artifacts/benchmark-results.json` |
| Security | Invalid TLS, cross-origin fixture, denied permission, sandbox status | partial: sandbox, TLS rejection, permission denial, and cross-origin isolation verified in restricted preview; the production new-window handler denies requests but a real pointer-driven popup acceptance is pending, as is content blocking | ADR-0001, `STATUS.md` |
| Matched resource comparison | Five alternating fresh pairs, one and ten completed local pages, PSS and viewport markers | partial: Lumen is lower at one tab and higher at ten under matched CSS metrics; Helium ten-tab helper churn produced 10 missing samples per checkpoint and compositor surfaces were not identical | `artifacts/helium-lumen-one-comparison.jsonl`, `artifacts/helium-lumen-ten-comparison.jsonl`, `STATUS.md` |
| Close-nine reclamation | Close nine visited tabs, wait, sample PSS and process count | partial: WebView ownership is released from the GTK container, but five runs showed no short-term PSS/process reduction in WebKitGTK | `artifacts/lumen-close-nine-fixed.jsonl`, `src/main.rs` |
| User-local launch/profile | Install desktop entry, launch outside checkout, inspect state/cache paths | verified: `scripts/install-user.sh` installs `Lumen Browser`; `--profile` enables restricted HTTPS and uses `~/.local/state/lumen-browser` plus `~/.cache/lumen-browser` | `scripts/install-user.sh`, `resources/lumen-browser.desktop.in` |
| Controlled tracking protection | Load page with good resource and tracker resource, inspect server requests, toggle site exception | partial: WebKitGTK filter blocks the controlled tracker while good resource loads; maintained list ingestion and a completed GUI exception round-trip remain pending | `artifacts/privacy-filter-evidence.json`, `fixtures/privacy-test.html`, WebKitGTK UserContentFilter API |
| Address/search | HTTPS URL, bare domain, search text, unsupported schemes, redirect URL | partial: normalization, provider setting, loading status, final committed URL, and scheme rejection are implemented; public-site error presentation and broader compatibility remain pending | `src/lib.rs`, `src/main.rs`, `tests/session.rs` |
| Everyday recovery | Keyboard tabs, bookmarks, searchable history, close/reopen, restart | partial: native controls and keyboard paths are implemented; deterministic persistence checks are pending, and pointer-driven link automation is unavailable on this host | `src/main.rs`, `STATUS.md` |
