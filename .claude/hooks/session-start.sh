#!/usr/bin/env bash
# Wires the git hooks and tells the agent which UX work item is active.
set -euo pipefail
cd "${CLAUDE_PROJECT_DIR:-.}"

if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  current="$(git config --get core.hooksPath || true)"
  [ "$current" = ".githooks" ] || git config core.hooksPath .githooks
fi

active=""
[ -f .claude/state/active-work ] && active="$(tr -d '[:space:]' < .claude/state/active-work)"

echo "Git rule: never add AI attribution to commits, trailers, PR titles or PR bodies."
pr_base="$(.github/scripts/pr-base.sh --offline 2>/dev/null || true)"
if [ -n "$pr_base" ]; then
  echo "PR rule: branch from and open PRs into the newest staging branch, $pr_base as of the last fetch. Run .github/scripts/pr-base.sh before you branch or open a PR."
else
  echo "PR rule: branch from and open PRs into the newest staging branch. Run .github/scripts/pr-base.sh to find it."
fi
ux_gate=""
[ -f .claude/ux-gate ] && ux_gate="$(tr -d '[:space:]' < .claude/ux-gate)"
if [ "$ux_gate" != "off" ]; then
  if [ -n "$active" ]; then
    status="$(grep -m1 -E '^status:' "docs/ux/work/$active/40-ux-contract.md" 2>/dev/null | awk '{print $2}' || true)"
    echo "Active UX work item: $active (contract status: ${status:-none})."
  else
    echo "No active UX work item. Start user-facing work with /ship."
  fi
fi
