# Contribution workflow

1. Search GitHub issues and PRs; comment on the relevant issue and request assignment when work may overlap. Open an issue to discuss large architecture changes, security-boundary changes, or major UI redesigns.
2. Fork `ershubhamkrsahu/lumen-browser` on GitHub.
3. Clone the fork and add upstream:

   ```sh
   git clone https://github.com/YOUR_GITHUB_USERNAME/lumen-browser.git
   cd lumen-browser
   git remote add upstream https://github.com/ershubhamkrsahu/lumen-browser.git
   git fetch upstream
   ```

4. Create a branch from current main, for example `git switch -c fix/sidebar-hover upstream/main`.
5. Implement one focused change. Add or update tests and documentation where appropriate.
6. Run the applicable commands from [DEVELOPMENT.md](DEVELOPMENT.md). Report failures honestly and include reproducible evidence.
7. If you are an external contributor, record a genuine, readable demonstration video using the safety guidance in [VIDEO_SUBMISSION_GUIDE.md](VIDEO_SUBMISSION_GUIDE.md). Attach it to the PR or provide an accessible video-hosting URL in the template's `Video URL:` field. The verified repository owner and explicitly authorized maintainers are exempt and may provide a video voluntarily. All other requirements apply to everyone.
8. Review the diff, commit with a descriptive message, and push:

   ```sh
   git diff --check
   git status --short
   git add PATHS_YOU_INTEND_TO_COMMIT
   git commit -m "fix(area): describe the change"
   git fetch upstream
   git rebase upstream/main
   git push -u origin YOUR_BRANCH
   ```

9. Open a PR targeting `main`, complete the template, link the issue where applicable, and, when required, confirm the video is accessible. Example:

   ```sh
   gh pr create --repo ershubhamkrsahu/lumen-browser \
     --base main --head YOUR_GITHUB_USERNAME:YOUR_BRANCH
   ```

10. Address reviewer feedback, push the revised branch, and rerun affected checks. If main advances, rebase onto `upstream/main` and push the updated branch; coordinate before force-pushing.
11. A maintainer reviews code, tests, security/privacy impact, and the video. Wait for approval and a maintainer to merge. Do not merge your own PR.

The PR validation workflow checks title, required sections, acknowledgments, and (for non-exempt authors) video URL shape. Exemptions use the trusted GitHub author identity and repository permission API; text and labels cannot grant an exemption. CI cannot prove a video is accessible, relevant, genuine, or shows the submitted revision; a maintainer must review those points. All other checks and review requirements apply to exempt maintainers too.
