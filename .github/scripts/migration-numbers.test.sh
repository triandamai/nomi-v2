#!/usr/bin/env bash
# Tests migration-numbers.sh: which sets of migration files it lets through and which it stops.
set -uo pipefail
script="$(cd "$(dirname "$0")" && pwd)/migration-numbers.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
failures=0

# check <name> <expected exit code> <text the output must hold> <files> [added] [others]
check() {
  local name="$1" want="$2" text="$3" got out
  printf '%b' "$4" > "$work/files"
  printf '%b' "${5:-}" > "$work/added"
  printf '%b' "${6:-}" > "$work/others"
  out="$("$script" "$work/files" "$work/added" "$work/others" 2>&1)"
  got=$?
  if [[ $got -ne $want || "$out" != *"$text"* ]]; then
    echo "FAIL $name: exit $got (wanted $want): $out"
    failures=$((failures + 1))
  else
    echo "ok   $name"
  fi
}

m=backend/migrations
r=relay/migrations

check "every number used once" 0 "" "$m/0245_a.sql\n$m/0246_b.sql\n"
check "two files with one number" 1 "0246" "$m/0246_design.sql\n$m/0246_observability.sql\n"
check "both files are named" 1 "$m/0246_observability.sql" "$m/0246_design.sql\n$m/0246_observability.sql\n"
check "leading zeros don't make another number" 1 "246" "$m/0246_a.sql\n$m/246_b.sql\n"
check "each folder counts by itself" 0 "" "$m/0001_a.sql\n$r/0001_b.sql\n"
check "up and down are one migration" 0 "" "$m/0001_a.up.sql\n$m/0001_a.down.sql\n"
check "another open PR took the number" 1 "#736" \
  "$m/0246_observability.sql\n" "$m/0246_observability.sql\n" "736\t$m/0246_design.sql\n"
check "another open PR with another number" 0 "" \
  "$m/0246_a.sql\n" "$m/0246_a.sql\n" "736\t$m/0247_b.sql\n"
check "another open PR with the same file" 0 "" \
  "$m/0246_a.sql\n" "$m/0246_a.sql\n" "745\t$m/0246_a.sql\n"
check "another PR clashing with a file already merged" 0 "" \
  "$m/0246_a.sql\n$m/0247_b.sql\n" "$m/0247_b.sql\n" "736\t$m/0246_c.sql\n"
check "the next free number is given" 1 "0249" \
  "$m/0246_a.sql\n$m/0247_b.sql\n" "$m/0247_b.sql\n" "736\t$m/0247_c.sql\n737\t$m/0248_d.sql\n"
check "no list of files" 1 "no migrations" ""

[[ $failures -eq 0 ]] || { echo "$failures failed"; exit 1; }
