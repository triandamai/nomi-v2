#!/usr/bin/env bash
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
script="$here/native-version.sh"
failures=0

expect_output() {
  local tag="$1"; shift
  local out
  out=$(env -u GITHUB_OUTPUT bash "$script" "$tag" 2>&1) || { echo "FAIL $tag exited non-zero: $out"; failures=$((failures + 1)); return; }
  local line
  for line in "$@"; do
    if ! grep -qxF "$line" <<< "$out"; then
      echo "FAIL $tag missing '$line' in: $out"
      failures=$((failures + 1))
      return
    fi
  done
  echo "ok   $tag"
}

expect_failure() {
  local tag="$1" message="$2"
  local out
  if out=$(env -u GITHUB_OUTPUT bash "$script" "$tag" 2>&1); then
    echo "FAIL $tag should have exited 1"
    failures=$((failures + 1))
  elif [ "$out" != "$message" ]; then
    echo "FAIL $tag wrong message: $out"
    failures=$((failures + 1))
  else
    echo "ok   $tag rejected"
  fi
}

overflow="Native versions go up to X.99.99, with at most 98 staging builds each."

expect_output native-v1.0.1-staging2 version=1.0.1 code=1000102 environment=staging suffix=-staging2
expect_output native-v1.2.3 version=1.2.3 code=1020399 environment=production suffix=
expect_failure native-v1.0.100 "$overflow"
expect_failure native-v1.100.0 "$overflow"
expect_failure native-v1.0.0-staging99 "$overflow"
expect_failure native-v1.0.0-staging0 "$overflow"
expect_failure v1.0.0 "not a native tag: v1.0.0"

out_file=$(mktemp)
GITHUB_OUTPUT="$out_file" bash "$script" native-v2.0.0 >/dev/null
if grep -qxF code=2000099 "$out_file"; then echo "ok   writes GITHUB_OUTPUT"; else echo "FAIL GITHUB_OUTPUT"; failures=$((failures + 1)); fi
rm -f "$out_file"

[ "$failures" -eq 0 ]
