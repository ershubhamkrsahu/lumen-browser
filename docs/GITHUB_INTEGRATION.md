# GitHub integration notes

The v0.0.5 modularized source was integrated on top of `origin/main` rather than by merging the two historical branches. At the time of integration, the local refactoring branch and GitHub `main` had different root commits and no merge base. The repository was not shallow; the roots had matching author, date, and subject but different trees, so a direct unrelated-history merge would have mixed two independently maintained snapshots.

The integration branch is based on the fetched GitHub `main` snapshot and applies the reviewed source changes from local baseline `f082143ef5a3062fdb22150a6187dea0556c2c8b` through local refactored HEAD `3d28c8433f1aa1488378ddcf96f1e33e79e8eae3`. Remote-only behavior was retained, including current home-page rendering, accent defaults, disabled-by-default gestures, and remote UI tokens. Files already removed on `main`, including historical screenshots and benchmark artifacts, were not reintroduced.

The original local branch and a bundle remain available locally as recoverable copies. The GitHub integration commit does not rewrite or force-push either history. Physical Hyprland acceptance is still a manual release gate; this integration branch must remain unmerged until it passes or the maintainer explicitly accepts that limitation.
