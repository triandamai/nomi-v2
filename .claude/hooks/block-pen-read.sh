#!/usr/bin/env bash
# Blocks direct Read/Grep on .pen files — inspect Nomi.pen through the Pencil MCP server instead.
set -euo pipefail

input=$(cat)
path=$(printf '%s' "$input" | node -e '
  let s = "";
  process.stdin.on("data", c => s += c);
  process.stdin.on("end", () => {
    try {
      const j = JSON.parse(s);
      const t = j.tool_input || {};
      process.stdout.write(String(t.file_path || t.path || ""));
    } catch {}
  });
' 2>/dev/null || true)

if [[ "$path" == *.pen ]]; then
  echo "Blocked: do not read .pen files directly ($path). Inspect them with the Pencil MCP server (mcp__pencil__execute / Get / ctx.bounds)." >&2
  exit 2
fi
