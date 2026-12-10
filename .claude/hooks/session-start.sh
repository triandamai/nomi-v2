#!/usr/bin/env bash
set -euo pipefail
cd "${CLAUDE_PROJECT_DIR:-.}"

if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  current="$(git config --get core.hooksPath || true)"
  [ "$current" = ".githooks" ] || git config core.hooksPath .githooks
fi

echo "Git rule: never add AI attribution to commits, trailers, PR titles or PR bodies (.githooks/commit-msg active)."
pr_base="$(.github/scripts/pr-base.sh --offline 2>/dev/null || true)"
if [ -n "$pr_base" ]; then
  echo "PR rule: branch from and open PRs into the newest staging branch, $pr_base as of the last fetch. Run .github/scripts/pr-base.sh before you branch or open a PR."
else
  echo "PR rule: branch from and open PRs into the newest staging branch. Run .github/scripts/pr-base.sh to find it."
fi
echo "Design Engineering (code-first): read frontend-new/src/lib/ui/INDEX.md, preview at /ds and /redesign, and follow docs/design-engineering-guide.md. All 20 skills are pre-bundled in .agents/skills/ and .claude/skills/."
