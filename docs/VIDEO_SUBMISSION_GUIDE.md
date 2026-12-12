# Pull request video guide

External contributors must include an accessible, genuine video demonstrating or explaining the submitted change in every pull request. This applies to UI/UX, features, bug fixes, performance, architecture, security, documentation, build/packaging, testing, and dependency changes. The verified repository owner and explicitly authorized maintainers are exempt from this video requirement; maintainers may provide a video voluntarily. Every other testing, documentation, security, and code-quality requirement remains mandatory for everyone. Screenshots and prose are useful supporting material, but never replace a required video.

CI determines exemptions using the pull request author's GitHub identity plus the repository's permission API. Claims in the pull request body, checkboxes, and labels do not grant an exemption.

## Recording

- Aim for 30 seconds to 3 minutes; longer is fine when needed.
- Keep text readable. Narration is optional; captions or brief on-screen labels can help.
- Use deterministic examples and disposable test profiles where possible.
- Show the actual submitted implementation and relevant checks, not a mockup or generated description.
- UI/UX: show prior behavior when available, updated interaction, relevant animation, responsive behavior, and applicable themes/settings.
- Bug: reproduce the issue first, then show the correction and important edge cases.
- Performance: show the benchmark, workload/method, and before/after results; explain variability.
- Backend/architecture: explain the changed module/boundary, run relevant tests, and show evidence existing behavior is preserved.
- Docs/tooling: show the updated material/tool and how it is used, including validation output.

## Attach and protect information

Attach the recording using GitHub's supported issue/PR video upload, or link an accessible video host such as YouTube, Vimeo, Loom, or a direct MP4/WebM/MOV URL. Check that reviewers can open the link without your account. Do not commit large recordings to Git history.

Before sharing, inspect the entire recording for passwords, API keys, tokens, SSH material, personal browsing history, cookies, private profile data, names/paths you do not wish to publish, and unrelated notifications. Re-record if sensitive data appears; blurring is acceptable only if the protected content cannot be recovered from the video. Use private maintainer review for security-sensitive demonstrations when public recording would disclose exploit details; the video remains required for external contributors.

In the PR template, include a plain machine-readable line:

```text
Video URL: https://...
```

The workflow rejects missing, placeholder, and image-only URLs. A passing check cannot establish that the video is accessible, genuine, relevant, or current; maintainers must verify those manually.
