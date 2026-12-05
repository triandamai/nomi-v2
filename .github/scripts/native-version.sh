#!/usr/bin/env bash
set -euo pipefail

TAG="${1:?usage: native-version.sh <native-v tag>}"
OUTPUT="${GITHUB_OUTPUT:-/dev/stdout}"
PRODUCTION_BUILD=99

if [[ ! "$TAG" =~ ^native-v([0-9]+)\.([0-9]+)\.([0-9]+)(-staging([0-9]+))?$ ]]; then
  echo "not a native tag: $TAG" >&2
  exit 1
fi

major=$((10#${BASH_REMATCH[1]}))
minor=$((10#${BASH_REMATCH[2]}))
patch=$((10#${BASH_REMATCH[3]}))
suffix=''
environment=production
build=$PRODUCTION_BUILD

if [ -n "${BASH_REMATCH[4]}" ]; then
  environment=staging
  build=$((10#${BASH_REMATCH[5]}))
  suffix="-staging${BASH_REMATCH[5]}"
  if [ "$build" -lt 1 ] || [ "$build" -gt 98 ]; then
    build=-1
  fi
fi

if [ "$minor" -gt 99 ] || [ "$patch" -gt 99 ] || [ "$build" -lt 0 ]; then
  echo "Native versions go up to X.99.99, with at most 98 staging builds each." >&2
  exit 1
fi

{
  echo "version=$major.$minor.$patch"
  echo "code=$((major * 1000000 + minor * 10000 + patch * 100 + build))"
  echo "environment=$environment"
  echo "suffix=$suffix"
} >> "$OUTPUT"
