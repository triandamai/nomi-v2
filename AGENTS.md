# Nomi — Agent Rules

- **Single PR into staging:** Branch from and target `origin/$(.github/scripts/pr-base.sh)`. Keep related work in one PR rather than stacked feature-branch PRs.
- **Push flow:** When asked to push, commit, push, and immediately open or update the PR.
- **Green CI:** Diagnose and fix every failing CI check at its root cause and watch until green.
- **No AI attribution:** Write Conventional Commits as a human author. Never credit an AI tool or model in commits, PRs, comments, tags, or release notes.
- **Test-first:** Write or update a failing test first, implement the minimal fix, and never report a check as passing without running it.
