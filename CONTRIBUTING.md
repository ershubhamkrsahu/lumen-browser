# Contributing to Lumen Browser

Thanks for your interest in Lumen. Lumen is an early-development Linux browser prototype built with Rust, GTK 3, WebKitGTK, and a React/TypeScript shell. The project explores a focused browser interface and native browser controls; it is not yet intended for unrestricted general browsing.

## Project approach

Keep changes focused, reviewable, and consistent with the current architecture. Preserve user data, browser behavior, accessibility, and security boundaries. Prefer existing components, libraries, and patterns. Avoid unnecessary abstractions, dependencies, broad rewrites, or unrelated formatting changes. Discuss major architectural changes, security-policy changes, and large UI redesigns in an issue before implementation.

## Find or discuss work

1. Search [open issues](https://github.com/ershubhamkrsahu/lumen-browser/issues) and pull requests for related work.
2. Comment on an issue with the problem, proposed scope, and relevant experience; ask a maintainer to assign it before starting work that could overlap another contributor.
3. For a bug, use the Bug report form. For a feature or design proposal, use the corresponding form. Discuss broad proposals before implementation.
4. Report security vulnerabilities through [SECURITY.md](SECURITY.md), not a public issue.

## Fork, clone, and branch

Create a fork on GitHub, then clone it and configure the canonical repository as `upstream`:

```sh
git clone https://github.com/YOUR_GITHUB_USERNAME/lumen-browser.git
cd lumen-browser
git remote add upstream https://github.com/ershubhamkrsahu/lumen-browser.git
git fetch upstream
git switch -c feat/short-description upstream/main
```

Use a branch prefix that describes the work: `feat/`, `fix/`, `perf/`, `refactor/`, `docs/`, `test/`, `chore/`, `ui/`, or `security/`. Keep each branch focused on one issue or closely related change.

## Development setup

See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for native dependencies, build and run commands, checks, and temporary-profile guidance. The supported source build is:

```sh
cd ui
bun install --frozen-lockfile
bun run build
cd ..
cargo build --release --locked
```

Run tests with `cargo test --locked` and, from `ui/`, `bun test`. Run `bun run build` for TypeScript checking and the production UI build. Do not use a personal browser profile for development or test recordings.

## Implement and verify

- Read nearby modules and documentation before changing code.
- Rust: format with `cargo fmt --all`; keep module visibility narrow, respect ownership and GTK main-thread rules, and avoid unnecessary `unsafe`, clones, or synchronization.
- React/TypeScript: reuse shared UI primitives, keep state ownership clear, clean up effects/listeners, use accessible labels and focus states, and preserve the existing design system.
- Add or update focused tests for changed behavior. Run checks appropriate to the affected area and report actual results; do not claim unrun tests passed.
- Describe performance claims with reproducible workload and measurements. Disclose security/privacy impact and any unverified behavior.
- Do not add dependencies, change stored formats, or alter security boundaries without discussing the impact first.

## Commits and pull requests

Use descriptive Conventional Commit messages where practical, such as `fix(sidebar): prevent hover flickering` or `docs: clarify local build steps`. Keep commits small enough to review and avoid bundling unrelated changes.

Before opening a PR, synchronize your branch and run applicable checks:

```sh
git fetch upstream
git rebase upstream/main
cargo fmt --all -- --check
cargo test --locked
cargo build --release --locked
(cd ui && bun install --frozen-lockfile && bun test && bun run build)
git push -u origin YOUR_BRANCH
gh pr create --repo ershubhamkrsahu/lumen-browser --base main --head YOUR_GITHUB_USERNAME:YOUR_BRANCH
```

Complete every section in the pull request template. **External contributors must include an accessible video demonstration for every pull request, regardless of change type.** The verified repository owner and explicitly authorized maintainers are exempt from this video requirement; maintainers may still provide a video when useful. All other testing, documentation, security, and code-quality requirements apply to everyone. Screenshots and written explanations do not replace a required video. See [docs/VIDEO_SUBMISSION_GUIDE.md](docs/VIDEO_SUBMISSION_GUIDE.md).

Respond to review comments with follow-up commits or a rebased branch; do not force-push unless a maintainer asks and the branch is safe to rewrite. Re-run affected checks after revisions. A maintainer reviews and merges accepted PRs; contributors should not merge their own PR unless a repository maintainer explicitly directs them to do so. Large architectural changes and major redesigns should have an agreed issue before coding.

## AI-assisted work

AI assistance is permitted. Contributors are responsible for every submitted line: understand it, verify behavior and APIs, run relevant checks, remove hallucinated interfaces and unnecessary dependencies, disclose substantial assistance, and be able to explain and maintain the change. An agent's statement that tests passed is not evidence. When required, the video must be a genuine recording of the submitted implementation. Video exemptions are determined from GitHub identity and repository permissions by CI, never from pull request text or labels.

## License and conduct

Contributions are distributed under the existing GPL-3.0-or-later license. There is no CLA. Submit only work you have the right to contribute and identify third-party code/assets and their licenses. Follow [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). For user help, see [SUPPORT.md](SUPPORT.md).
