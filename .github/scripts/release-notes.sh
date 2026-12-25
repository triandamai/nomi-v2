#!/usr/bin/env bash
# The GitHub release of a deploy tag, and the release notes the frontend-new image carries.
#
#   release-notes.sh <tag> <staging|production>
#
# 1. Makes sure the tag has a GitHub release with notes: a release published by hand keeps its
#    notes; one without notes (or a tag pushed with no release) gets GitHub's generated notes since
#    the previous tag of the same environment, so staging compares with staging and production
#    with production. A staging release is never marked Latest: that stays production's.
# 2. Writes `notes=<base64 JSON>` to $GITHUB_OUTPUT: this environment's latest releases, from the
#    tag's own back (at most MAX_RELEASES), for frontend-new's RELEASE_NOTES build arg
#    (frontend-new/release-notes.js). Kept under MAX_BYTES, so the build's environment can hold it.
#
# Needs GH_TOKEN (contents: write) and GITHUB_REPOSITORY. Never fails the deploy: without notes
# the app simply shows none.
set -uo pipefail

TAG="$1"
ENVIRONMENT="$2"
REPO="${GITHUB_REPOSITORY:?}"
OUTPUT="${GITHUB_OUTPUT:-/dev/stdout}"
MAX_RELEASES=10
# One environment variable may hold at most 128 KiB on Linux; leave room to spare.
MAX_BYTES=100000

case "$ENVIRONMENT" in
  staging) PATTERN='^v[0-9]+\.[0-9]+\.[0-9]+-staging[0-9]*$' ;;
  production) PATTERN='^v[0-9]+\.[0-9]+\.[0-9]+(\.(patch|hotfix)[1-9][0-9]*)?$' ;;
  desk-staging) PATTERN='^desk-v[0-9]+\.[0-9]+\.[0-9]+-staging[0-9]*$' ;;
  desk-production) PATTERN='^desk-v[0-9]+\.[0-9]+\.[0-9]+(\.(patch|hotfix)[1-9][0-9]*)?$' ;;
  native-staging) PATTERN='^native-v[0-9]+\.[0-9]+\.[0-9]+-staging[0-9]*$' ;;
  native-production) PATTERN='^native-v[0-9]+\.[0-9]+\.[0-9]+$' ;;
  refs-production) PATTERN='^refs-v[0-9]+\.[0-9]+\.[0-9]+(\.(patch|hotfix)[1-9][0-9]*)?$' ;;
  gallery-staging) PATTERN='^gallery-v[0-9]+\.[0-9]+\.[0-9]+-staging[0-9]*$' ;;
  gallery-production) PATTERN='^gallery-v[0-9]+\.[0-9]+\.[0-9]+(\.(patch|hotfix)[1-9][0-9]*)?$' ;;
  *) echo "::error::environment must be staging, production, desk-staging, desk-production, native-staging, native-production, refs-production, gallery-staging or gallery-production, not '$ENVIRONMENT'"; exit 1 ;;
esac

# --- 1. The tag's release ---------------------------------------------------------------------
previous=$(gh api "repos/$REPO/tags" --paginate --jq '.[].name' 2>/dev/null \
  | grep -E "$PATTERN" | grep -vxF "$TAG" \
  | { cat; echo "$TAG"; } | sort -V | awk -v tag="$TAG" '$0 == tag { print previous; exit } { previous = $0 }')
echo "previous $ENVIRONMENT tag: ${previous:-none}"

generate_args=(-f "tag_name=$TAG")
[ -n "$previous" ] && generate_args+=(-f "previous_tag_name=$previous")
notes_file=$(mktemp)
if ! gh api "repos/$REPO/releases/generate-notes" "${generate_args[@]}" --jq .body > "$notes_file"; then
  echo "::warning::couldn't generate release notes for $TAG"
  : > "$notes_file"
fi

case "$ENVIRONMENT" in
  native-*)
    { printf '%s\n\n' "These builds are unsigned. macOS asks before opening the app, iOS needs re-signing before it installs, and each Android build uses a new signing key, so uninstall the previous version before installing this one."; cat "$notes_file"; } > "$notes_file.unsigned" \
      && mv "$notes_file.unsigned" "$notes_file"
    ;;
esac

existing_body=$(gh release view "$TAG" --repo "$REPO" --json body --jq .body 2>/dev/null)
if [ $? -ne 0 ]; then
  latest=true
  create_args=()
  case "$ENVIRONMENT" in
    staging) latest=false ;;
    desk-staging) latest=false; create_args+=(--prerelease) ;;
    desk-production) latest=false ;;
    native-staging) latest=false; create_args+=(--prerelease) ;;
    native-production) latest=false ;;
    gallery-staging) latest=false; create_args+=(--prerelease) ;;
    refs-production|gallery-production) latest=false ;;
  esac
  gh release create "$TAG" --repo "$REPO" --verify-tag --title "$TAG" --notes-file "$notes_file" --latest="$latest" ${create_args[@]+"${create_args[@]}"} \
    && echo "created the release for $TAG" \
    || echo "::warning::couldn't create the release for $TAG"
elif [ -z "${existing_body//[[:space:]]/}" ] && [ -s "$notes_file" ]; then
  gh release edit "$TAG" --repo "$REPO" --notes-file "$notes_file" \
    && echo "added generated notes to the release for $TAG" \
    || echo "::warning::couldn't update the release for $TAG"
else
  echo "the release for $TAG already has notes; keeping them"
fi

case "$ENVIRONMENT" in native-*|desk-*|refs-*|gallery-*) exit 0 ;; esac

# --- 2. The notes the image carries ------------------------------------------------------------
releases=$(gh api "repos/$REPO/releases?per_page=100" 2>/dev/null) || releases='[]'
count=$MAX_RELEASES
encoded=''
while [ "$count" -gt 0 ]; do
  encoded=$(jq -c --arg tag "$TAG" --arg env "$ENVIRONMENT" --arg pattern "$PATTERN" --argjson count "$count" '
    [ .[] | select(.draft | not) | select(.tag_name | test($pattern)) ]
    | sort_by(.published_at) | reverse
    | ((map(.tag_name) | index($tag)) // 0) as $at
    | .[$at:] | .[:$count]
    | { environment: $env, releases: map({ version: .tag_name, name: (.name // .tag_name), publishedAt: .published_at, url: .html_url, body: (.body // "") }) }
  ' <<< "$releases" | base64 -w0) || encoded=''
  [ "${#encoded}" -le "$MAX_BYTES" ] && break
  count=$((count - 1))
  encoded=''
done

echo "notes=$encoded" >> "$OUTPUT"
echo "release notes for the image: $count release(s), ${#encoded} bytes"
