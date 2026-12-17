#!/usr/bin/env bash
set -euo pipefail

payload="$(cat || true)"
[ -z "$payload" ] && exit 0

file_path="$(python3 -c '
import json, sys
try:
    data = json.loads(sys.argv[1])
except Exception:
    sys.exit(0)
inp = data.get("tool_input") or {}
print(inp.get("file_path") or inp.get("path") or "")
' "$payload" 2>/dev/null || true)"

[ -z "$file_path" ] && exit 0

notes=()
emit() {
  [ "${#notes[@]}" -eq 0 ] && return 0
  python3 -c 'import json, sys; print(json.dumps({"hookSpecificOutput": {"hookEventName": "PostToolUse", "additionalContext": "\n".join(sys.argv[1:])}}))' "${notes[@]}"
}
trap emit EXIT

repo_root="${CLAUDE_PROJECT_DIR:-$(pwd)}"
rel="${file_path#"$repo_root"/}"

case "$rel" in
  frontend-new/src/routes/admin/*|frontend-new/src/routes/design-system/*|frontend-new/src/routes/ds/*|frontend-new/src/routes/flows/*|frontend-new/src/routes/redesign/*)
    ;;
  frontend-new/src/routes/*)
    route_dir="${rel#frontend-new/src/routes}"
    route_dir="${route_dir%/*}"
    [ -z "$route_dir" ] && route_dir="/"
    flows_dir="$repo_root/docs/ux/flows"
    if [ -d "$flows_dir" ]; then
      stories="$(grep -l -F -- "\`$route_dir\`" "$flows_dir"/*.md 2>/dev/null | xargs -n1 basename 2>/dev/null | sed 's/\.md$//' | tr '\n' ' ' || true)"
      if [ -n "$stories" ]; then
        missing_pens=""
        for s in $stories; do
          [ ! -f "$flows_dir/$s.pen" ] && missing_pens="$missing_pens $s.pen"
        done
        if [ -n "$missing_pens" ]; then
          notes+=("User stories for $route_dir: ${stories}— update their .md AND create missing .pen flow files (${missing_pens# }) via /flows or node scripts/seed-story-pens.mjs in this PR.")
        else
          notes+=("User stories for $route_dir: ${stories}— keep both docs/ux/flows/<story>.md and <story>.pen (screens + flow arrows) synced in this PR and verify at /flows.")
        fi
      else
        notes+=("No user story covers $route_dir yet. Add one (+ starter .pen): node scripts/new-user-story.mjs <DOMAIN> <slug> \"<title>\" --route \"$route_dir\"")
      fi
    fi
    ;;
esac

case "$rel" in
  frontend-new/src/lib/ui/*|frontend-new/src/routes/ds/*|frontend-new/src/routes/redesign/*)
    ;;
  *)
    exit 0
    ;;
esac

[ ! -f "$file_path" ] && exit 0

warnings=()

case "$rel" in
  frontend-new/src/lib/ui/primitives/*.svelte|frontend-new/src/lib/ui/blocks/*.svelte|frontend-new/src/lib/ui/shells/*.svelte)
    ui_rel="${rel#frontend-new/}"
    index_file="$repo_root/frontend-new/src/lib/ui/INDEX.md"
    if [ -f "$index_file" ] && ! grep -q "\`$ui_rel\`" "$index_file"; then
      warnings+=("Sync INDEX.md: '$ui_rel' is not listed in frontend-new/src/lib/ui/INDEX.md (and add a specimen in /ds if promoted).")
    fi
    if grep -qE "from '\$app/|from \"\$app/|from '\$lib/server/|from \"\$lib/server/|\bfetch\(" "$file_path"; then
      warnings+=("Presentational boundary: '$rel' should not import \$app/*, \$lib/server/*, or call fetch(). Pass data via props.")
    fi
    ;;
esac

case "$rel" in
  *.svelte)
    if grep -qE 'transition[[:space:]]*:[[:space:]]*all\b|transition-all\b' "$file_path"; then
      warnings+=("Motion guard: avoid 'transition: all' / 'transition-all' in $rel; specify explicit properties.")
    fi
    if grep -qE 'type="number"' "$file_path" && grep -qiE 'otp|code|pin|verification' "$file_path"; then
      warnings+=("Input guard: use type=\"text\" inputmode=\"numeric\" autocomplete=\"one-time-code\" instead of type=\"number\" in $rel.")
    fi
    if awk '/<style/{flag=1;next}/<\/style>/{flag=0}flag' "$file_path" | grep -qE '#[0-9a-fA-F]{3,8}\b'; then
      warnings+=("Token guard: raw hex color found in <style> of $rel; use var(--nv-*) OKLCH tokens from tokens.css.")
    fi
    ;;
esac

if [ "${#warnings[@]}" -gt 0 ]; then
  notes+=("Design Guard ($rel):")
  for w in "${warnings[@]}"; do
    notes+=("  - $w")
  done
  notes+=("  Run: cd frontend-new && npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/")
fi

exit 0
