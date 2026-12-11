# Contributing to Lumen

Thanks for helping improve Lumen. Contributions are welcome through GitHub issues and pull requests.

## Before opening a pull request

- For a new feature or a change to browser security behavior, open an issue first to agree on scope.
- Keep pull requests focused. Explain the problem, the user-visible behavior, and any trade-offs.
- Update the README or relevant docs when behavior, setup, or limitations change.
- Include UI screenshots for changes that alter the browser chrome or settings pages.
- Do not claim general browsing safety or production-grade content blocking without evidence for the specific engine build and behavior.

## Local checks

Run the relevant checks before requesting review:

```sh
cargo test --locked
cargo build --release --locked
cd ui
bun install --frozen-lockfile
bun test
bun run build
```

Format Rust changes with `cargo fmt`. Keep React changes typed and accessible: controls need labels, keyboard operation, and visible focus. Do not commit build output beyond the tracked `ui/dist` bundle required by the installer.

## Pull request acceptance

Maintainers review pull requests before merging. A change is ready to accept when:

1. Its purpose and user-visible effects are clear, and it stays within the agreed scope.
2. Relevant Rust and UI checks pass, or any environment-specific failure is documented with evidence.
3. The change preserves profile data, validates input at trust boundaries, and does not weaken navigation, TLS, sandbox, IPC, or permission defaults without an explicit security review.
4. UI changes remain usable with a keyboard and screen reader labels, and include a screenshot when the interface changes.
5. Documentation describes new behavior and honest limitations.
6. The diff contains no credentials, personal profile data, unrelated generated files, or unexplained benchmark claims.

Review may request changes or decline a pull request that does not meet these criteria. A passing build alone does not guarantee acceptance; maintainers make the final decision and will explain requested changes where possible.

## License and contribution terms

Lumen is GPL-3.0-or-later. By submitting a contribution, you agree that it may be distributed under that license. There is no Contributor License Agreement (CLA). Please only submit work you have the right to contribute, and identify third-party code or assets with their license and source.

## Conduct

Keep discussion respectful, specific, and constructive. See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
