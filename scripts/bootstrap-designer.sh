#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

echo "=== Nomi Design Engineering Bootstrap ==="

if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  git config core.hooksPath .githooks
  echo "[ok] Git hooks wired to .githooks (enforces zero AI attribution on commits)"
fi

chmod +x .claude/hooks/*.sh .githooks/* scripts/*.sh 2>/dev/null || true

if ! command -v node >/dev/null 2>&1; then
  echo "[missing] Node.js v22+ is required. Install via https://nodejs.org or nvm."
  exit 1
fi
echo "[ok] Node $(node -v) · npm $(npm -v)"

if command -v gh >/dev/null 2>&1; then
  if gh auth status >/dev/null 2>&1; then
    echo "[ok] GitHub CLI authenticated"
  else
    echo "[action] Run 'gh auth login' before opening PRs"
  fi
else
  echo "[tip] Install GitHub CLI ('brew install gh') to open and watch PRs from terminal"
fi

skill_count="$(find .claude/skills -maxdepth 2 -name SKILL.md | wc -l | tr -d ' ')"
agent_links="$(find -L .agents/skills -maxdepth 2 -name SKILL.md | wc -l | tr -d ' ')"
echo "[ok] Repo skills ready: $skill_count skills in .claude/skills/ ($agent_links linked in .agents/skills/)"

if [ ! -d frontend-new/node_modules ]; then
  echo "[setup] Installing frontend-new dependencies..."
  (cd frontend-new && npm ci)
else
  echo "[ok] frontend-new/node_modules already installed"
fi

pr_base="$(.github/scripts/pr-base.sh --offline 2>/dev/null || echo 'staging/0.1.41')"

echo ""
echo "Ready! Next steps:"
echo "  1. Start live dev server:   cd frontend-new && npm run dev"
echo "  2. Open UI Flow Book:       http://localhost:5175/flows"
echo "  3. Open Design System:      http://localhost:5175/ds"
echo "  4. Read the playbook:       docs/design-engineering-guide.md"
echo "  5. Branch from staging:     git fetch origin && git checkout -b feat/kan-XX-name origin/$pr_base"
echo "  6. Local UI lint gate:      cd frontend-new && npx vitest run --project unit src/lib/flows/ src/lib/ui/lint/ src/lib/ds/lint/"
echo ""
echo "Reminder: zero AI attribution in commits, trailers, PR titles, or PR bodies."
