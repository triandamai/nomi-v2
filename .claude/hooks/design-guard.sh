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

repo_root="${CLAUDE_PROJECT_DIR:-$(pwd)}"
rel="${file_path#"$repo_root"/}"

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
  echo "Design Guard ($rel):"
  for w in "${warnings[@]}"; do
    echo "  - $w"
  done
  echo "  Run: cd frontend-new && npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/"
fi

exit 0
