# Pull request review guidelines

Reviewers should evaluate the change against the issue and current browser behavior, not only whether it compiles.

## Review areas

- **Scope and correctness:** focused diff, expected behavior, edge cases, errors, and no unrelated changes.
- **Architecture:** clear responsibilities, dependency direction, state ownership, minimal public surface, and no competing abstractions.
- **Rust/native integration:** ownership and lifetimes, GTK main-thread constraints, callback ordering, WebKitGTK lifecycle, cleanup, and actionable error handling.
- **React/TypeScript:** component identity, state/effect lifecycle, listener cleanup, IPC boundaries, useful types, and reuse of existing UI primitives.
- **Security and privacy:** URL and IPC validation, filesystem access, sandbox, TLS, permissions, private-profile separation, storage formats, and sensitive logging.
- **Performance:** reproducible workloads and measurements for material claims; do not infer gains from a successful build.
- **Accessibility and visual consistency:** keyboard/focus behavior, labels, contrast, reduced motion, themes, and consistency with the current interface.
- **Tests and docs:** relevant tests actually run, limitations recorded, and docs reflect the implementation.
- **Video requirement:** external contributors must provide an accessible, genuine video relevant to this exact submitted revision. The verified repository owner and explicitly authorized maintainers are exempt and may provide one voluntarily. Screenshots do not substitute when a video is required.

## Do not merge when

- An external contributor's required video is missing, inaccessible, or does not demonstrate the submitted change.
- Required validation fails or unresolved regressions/security/privacy concerns remain.
- A dependency is unnecessary, a security boundary was weakened without review, or stored data compatibility is unexplained.
- Significant architecture concerns, unresolved review comments, or required approval remain.

Automated PR validation only checks description structure and video URL shape. It does not establish video relevance or accessibility. Maintainers must open the video and review the content. The repository currently has a single verified maintainer account; independent approval may not be available. CODEOWNERS requests ownership but does not itself enforce approval. Any branch-rule limitation must be stated rather than bypassed.

Current `main` protection requires a pull request, the `validate-pr-description` check, and resolved review conversations; it blocks force-pushes and branch deletion and applies to administrators. The repository has one verified maintainer, so GitHub cannot require an independent approval without preventing that maintainer from approving or merging their own contribution. The current rule therefore requires zero approvals and does not require a CODEOWNERS approval. Contributors must still wait for maintainer review; the owner reviews changes manually. Enable one required approval and CODEOWNERS enforcement after a second maintainer is available.
