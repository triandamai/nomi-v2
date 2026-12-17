#!/usr/bin/env bash
# Track a task on the Nomi Portal board without an MCP client.
#   NOMI_PORTAL_URL=https://portal.nomi.build NOMI_PORTAL_TOKEN=npt_… scripts/nomi-task.sh start "Retry failed checkout payments"
#   scripts/nomi-task.sh start "Title" [issueKey]      picks up the matching card (or KEY), else creates one
#   scripts/nomi-task.sh update KAN-62 <in_progress|review|blocked|done> ["note"]
#   scripts/nomi-task.sh assign KAN-62 <name|email|me> [status]
#   scripts/nomi-task.sh link-pr KAN-62 https://github.com/owner/repo/pull/123
#   scripts/nomi-task.sh complete KAN-62 "summary"
#   scripts/nomi-task.sh find "words"
set -euo pipefail

: "${NOMI_PORTAL_URL:?Set NOMI_PORTAL_URL, e.g. https://portal.nomi.build}"
: "${NOMI_PORTAL_TOKEN:?Set NOMI_PORTAL_TOKEN to an npt_ token from Portal → Settings → Agents & MCP}"

json() { node -e 'const [k,...v]=process.argv.slice(1);const o={};for(let i=0;i<k.split(",").length;i++){const key=k.split(",")[i];if(v[i]!==undefined&&v[i]!=="")o[key]=v[i]}process.stdout.write(JSON.stringify(o))' "$@"; }

branch="$(git rev-parse --abbrev-ref HEAD 2>/dev/null || true)"
action="${1:-}"
shift || true
case "$action" in
  start) body="$(json title,issueKey,branch,agentName "${1:-}" "${2:-}" "$branch" "${NOMI_AGENT_NAME:-Shell}")" ;;
  update) body="$(json issueKey,status,note,agentName "${1:-}" "${2:-}" "${3:-}" "${NOMI_AGENT_NAME:-Shell}")" ;;
  assign) body="$(json issueKey,assignee,status,agentName "${1:-}" "${2:-}" "${3:-}" "${NOMI_AGENT_NAME:-Shell}")" ;;
  link-pr) body="$(json issueKey,prUrl,branch,agentName "${1:-}" "${2:-}" "$branch" "${NOMI_AGENT_NAME:-Shell}")" ;;
  complete) body="$(json issueKey,summary,agentName "${1:-}" "${2:-}" "${NOMI_AGENT_NAME:-Shell}")" ;;
  find) body="$(json query "${1:-}")" ;;
  *) sed -n '2,9p' "$0" | sed 's/^# \{0,1\}//'; exit 2 ;;
esac

curl -sS --fail-with-body -X POST "${NOMI_PORTAL_URL%/}/api/agent-tasks/$action" \
  -H "Authorization: Bearer $NOMI_PORTAL_TOKEN" \
  -H 'Content-Type: application/json' \
  --data "$body"
echo
