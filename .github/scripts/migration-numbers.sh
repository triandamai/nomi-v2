#!/usr/bin/env bash
# Stops two migrations from sharing a number: sqlx applies each number once, so the server can't
# start with both, and git sees no conflict because the file names differ.
#
#   migration-numbers.sh <files> [added] [others]
#
# files:  every migration path, one per line
# added:  the paths this PR adds
# others: what other open PRs into the same branch add, "<PR number><tab><path>" per line
set -euo pipefail

files="$1"
added="${2:-/dev/null}"
others="${3:-/dev/null}"

if ! grep -q . "$files"; then
  echo "::error::Found no migrations to check."
  exit 1
fi

awk -F '\t' '
  function split_path(path) {
    name = path; sub(/.*\//, "", name)
    folder = substr(path, 1, length(path) - length(name) - 1)
    sub(/\.(up|down)\.sql$/, ".sql", name)
    number = name; sub(/_.*/, "", number)
    valid = (name ~ /^[0-9]+_.*\.sql$/)
    key = folder SUBSEP (number + 0)
  }
  function took() { if (number + 0 > highest[folder]) highest[folder] = number + 0 }
  function clash(message) { clashes[++count] = message; where[count] = folder }

  $0 == "" { next }
  list == "files" {
    split_path($1); if (!valid) next
    took()
    if ((key in owner) && owner[key] != name) clash(number " is used by both " path[key] " and " $1)
    else { owner[key] = name; path[key] = $1 }
    next
  }
  list == "added" { split_path($1); if (valid) { mine[key] = name; mine_path[key] = $1 }; next }
  list == "others" {
    split_path($2); if (!valid) next
    took()
    if ((key in mine) && mine[key] != name)
      clash(number " is used by both " mine_path[key] " and PR #" $1 " (" $2 ")")
  }
  END {
    for (i = 1; i <= count; i++)
      printf "::error::Migration %s. Rename the one that is not merged yet; the next free number in %s is %04d.\n", clashes[i], where[i], highest[where[i]] + 1
    if (count) exit 1
    print "Every migration has its own number."
  }
' list=files "$files" list=added "$added" list=others "$others"
