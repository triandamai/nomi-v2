# Native app releases

Date: 5 Dec 2026 · Branch: `feat/desk-native-releases` (from `staging/0.1.33`)

## Intent

Desk can release the web/backend platform today. The team also ships native apps (desktop, Android, iOS
from `native/`), but nothing builds or publishes them on a release. This change adds that:

- **Native releases in desk.** A release has a category: **Platform** (today's) or **Native app**.
- **A native release pipeline.** Publishing a native release builds every native app and attaches the
  files to that tag's GitHub release, for staging and for production.
- **The backend URL leaves the repo.** The native apps get their backend URL from GitHub Actions
  secrets. It is never committed.

## Goals

- Native apps have their own version line and tags, independent of the platform version:
  - staging: `native-vX.Y.Z-stagingN`
  - production: `native-vX.Y.Z`
- A native tag starts `native-release.yml`, which builds and attaches these files to the tag's GitHub
  release:
  - macOS `.dmg`
  - Linux `.deb`
  - Windows `.msi`
  - Android `.apk`
  - iOS `.ipa`
- A staging native build talks to the staging backend. A production build talks to production.
- `nomi.apiUrl` is gone from `native/gradle.properties`. CI reads it from secrets; developers keep it
  locally.
- Desk releases a native version exactly as it releases the platform: draft, notes, 2 approvals for
  production, publish, and live pipeline progress.

## Non-goals

- App store or Play Store submission, TestFlight, and auto-update feeds.
- Code signing and notarization (see Approaches).
- Changing the platform's tags or what `staging.yml` and `release.yml` do.

## Anti-goals

- A backend URL anywhere in the repo, in a log, or in a workflow file.
- A native tag that starts a platform deploy, or a platform tag that starts a native build.
- A production native build pointed at the staging backend, or the other way round.

## Constraints and what exists

- **Workflow triggers.** `staging.yml` triggers on `v*.*.*-staging*` and `release.yml` on `v*.*.*`.
  GitHub tag filters match the whole tag name, so `native-v…` starts neither.
- **Where the URL is read today.** `native/gradle.properties` has `nomi.apiUrl=https://api-staging.nomi.build`. It is read by:
  - `shared/network/build.gradle.kts`, which compiles it into the shared code as `HOSTED_API_URL`
  - `androidApp/build.gradle.kts`, into `BuildConfig`, with a `nomi.apiUrl.release` override and an
    https check for release builds
  - the iOS Xcode build phase, which reads it with `sed` from `gradle.properties`, with a
    `NOMI_API_URL` override
  - desktop, which uses `HOSTED_API_URL` unless `-Dnomi.apiUrl` or `NOMI_API_URL` is set
- **Version.** It comes from `nomi.versionName` / `nomi.versionCode` in `gradle.properties`. The iOS
  `MARKETING_VERSION` and `CURRENT_PROJECT_VERSION` live in `project.yml`.
- **Existing native workflow.** `native.yml` already builds every platform on PRs, as debug or
  unsigned artifacts. Its build steps (Rust toolchain targets, Android SDK platform, NDK, cargo cache)
  are the recipe the release workflow reuses.
- **Desk releases.** Desk releases are keyed by branch kind:
  - `staging/*` → staging, `release/*` → production
  - the tag is derived from the branch version (`semver.ts` `tagFor`)
  - the run is found by workflow name (Staging / Release)

## Approaches

- **Chosen: own versions and tags.** Native releases are separate from platform releases. Desk tags
  `native-vX.Y.Z[-stagingN]` on a `staging/*` or `release/*` branch, and only the native pipeline runs.
- *Rejected:* build native on every platform tag. It is simpler, but every web release would produce
  new native builds at the platform version.
- **Signing (builder's call, check it).** The first version ships **unsigned** artifacts:
  - The Android release APK is signed with a throwaway debug key, so it installs.
  - The macOS `.dmg` is not notarized, so Gatekeeper asks.
  - The iOS `.ipa` is unsigned and installs only after re-signing.

  The release notes say so. Signing becomes a follow-up once the certificates exist as secrets
  (Android keystore, Apple certificate and profile).

## Design

### Backend URL

- **Committed file.** Delete `nomi.apiUrl` from `native/gradle.properties`. The comment there says
  where it goes now.
- **Gradle.** It reads `nomi.apiUrl` as it does today, from any Gradle property source:
  - `-Pnomi.apiUrl=…` (CI)
  - `~/.gradle/gradle.properties` (a developer's machine)
- **Without it:**
  - Release builds (Android release tasks, iOS Release, desktop packaging) fail with: "Set nomi.apiUrl
    (an https URL) in ~/.gradle/gradle.properties or pass -Pnomi.apiUrl=…".
  - Debug builds, tests and IDE syncs compile with an empty `HOSTED_API_URL`. A debug app with no URL
    shows the existing "no backend" error path.
- **iOS.** The build phase stops reading `gradle.properties` with `sed`. It uses `NOMI_API_URL` when
  set; otherwise it asks Gradle, so `~/.gradle/gradle.properties` works there too.
- **Secrets:**
  - `STAGING_NATIVE_API_URL` and `NATIVE_API_URL` for the two environments.
  - `native.yml` (PR CI) passes `STAGING_NATIVE_API_URL` when present; tests don't need it.
  - Values are masked by Actions and never echoed.

### Versions in the build

- `native-release.yml` passes `-Pnomi.versionName=X.Y.Z` and `-Pnomi.versionCode=<code>`. The code is:

  `major*1000000 + minor*10000 + patch*100 + (stagingN for staging, 99 for production)`

  So a production build always installs over its own staging builds, and staging3 over staging2.
- iOS: `MARKETING_VERSION=X.Y.Z` and `CURRENT_PROJECT_VERSION=<code>` on the `xcodebuild` command line.
- The committed `nomi.versionName` / `nomi.versionCode` stay as the local default.

### `native-release.yml`

- **Trigger:** tags `native-v*.*.*`. Its environment is staging when the tag has `-staging`,
  production otherwise.
- **Jobs:**
  1. `meta`: parses the tag into version, code and environment, and fails on a malformed tag.
  2. `tests`: calls the existing `native.yml` test jobs. `native.yml` gains a `workflow_call` trigger,
     the same pattern `release.yml` uses with `backend.yml`.
  3. Build jobs, all `needs: [meta, tests]`, each with the matching URL secret:
     - `android`: `assembleRelease`, an APK signed with a throwaway key
     - `desktop` matrix over Linux, macOS and Windows: `packageDistributionForCurrentOS`
     - `ios`: an unsigned Release archive zipped into a `.ipa`
  4. `publish`: needs every build. It downloads the artifacts, renames them to
     `nomi-<version>[-stagingN]-<platform>.<ext>`, and runs `gh release upload <tag> --clobber`.
     - If the release doesn't exist yet (desk is still creating it), it creates it, using
       `release-notes.sh` with a native mode.
     - Desk's publish already overwrites the body if it loses that race.
- `release-notes.sh` gains `native-staging` and `native-production` environments, with patterns
  `^native-v…-staging[0-9]*$` and `^native-v…$`. The previous tag is then the previous native tag of
  the same environment. A native release is never marked Latest: Latest stays the platform's
  production release.

### Desk

- **Data.** Migration `005_release_category.sql` adds `releases.category` (`platform` | `native`,
  default `platform`).
- **Versions (`semver.ts`):**
  - Parse `native-vX.Y.Z[-stagingN]` tags apart from platform tags. Platform parsing ignores native
    tags, so they never feed platform suggestions.
  - `nativeTagFor(env, version, tags)`:
    - staging → `native-vX.Y.Z-staging(N+1)`
    - production → `native-vX.Y.Z`, unavailable once that tag exists
  - Native version suggestions:
    - staging: the next patch, minor and major after the highest native tag, plus versions that have
      staging tags but no production tag
    - production: versions that have a native staging tag and no production tag
- **New release panel:**
  - A **Platform | Native app** toggle sits above the branch picker.
  - Native adds a version field with those suggestions.
  - The branch still decides the environment (`staging/*` → staging, `release/*` → production).
  - The panel shows the resulting tag, the head commit and the previous tag, as today.
- **Draft, approvals, publish:** unchanged rules, including 2 approvals on the exact commit for
  production. The GitHub release is created as a prerelease for staging. It is never Latest for either
  environment.
- **Pipeline:** the lookup picks the workflow by category (Staging / Release / Native Release) and shows
  its jobs as today. When the run finishes, the panel lists the attached files with download links (from
  the GitHub release's assets).
- **Releases list:** each row shows its category ("Native app" chip). Filtering is not in scope.
- **Branches page:** unchanged. "Release this branch" opens the panel on Platform. The toggle switches
  it.
- **Five states:**
  - Native adds "No native releases yet" to the empty state.
  - Loading says "Looking for the Native Release run for native-v1.0.1-staging1…".
  - The errors reuse "GitHub said: …".

### Testing

- Unit: native tag parsing and suggestions, `nativeTagFor`, the version code formula, and that platform
  functions ignore native tags.
- DB tests: a native draft on a staging branch, on a release branch, approvals, publish with a fake
  GitHub.
- The workflow: `actionlint`, and one real staging run in the sandbox repo or on `staging/0.1.33` after
  merge, with the secrets set.

## Calls I made (check these)

- Tag prefix `native-v`, and native versions that start from the current `1.0.0`.
- Unsigned artifacts for now, with signing as a follow-up.
- Windows `.msi` is included, read from "desktop app".
- Secret names `STAGING_NATIVE_API_URL` and `NATIVE_API_URL`.
- The local URL lives in `~/.gradle/gradle.properties`.
- Native releases are never marked Latest on GitHub.
- The version code formula above.

## Settled after the builder check

- **Branch and version.**
  - For a native release, the branch supplies only the environment (`staging/*` → staging,
    `release/*` → production) and the commit.
  - The native version comes from its own field. Nothing ties it to the branch's platform version.
  - The previous tag is the previous native tag of the same environment.
  - Any branch head may be tagged, with no check that `native/**` changed. The 2-approvals-on-the-exact-commit
    rule holds for native production as for platform.
- **Finding the run.**
  - The workflow is named `Native Release`. Desk finds the run as today: by the tag's sha, the push
    event, and `head_branch === tag`. It also checks that the workflow name matches the category.
  - The test jobs reached through `workflow_call` show as jobs of that same run.
  - Only `staging.yml` and `release.yml` have tag triggers today, so nothing else reacts to `native-v*`.
- **URL in each build.**
  - Gradle builds get `-Pnomi.apiUrl=…` from the secret.
  - `xcodebuild` gets `NOMI_API_URL=…` as a build setting.
  - The Gradle-property fallback in the iOS build phase is for local development only.
- **Desktop version.**
  - `packageVersion` is `X.Y.Z` for both environments, because `.msi` and `.dmg` can't carry a staging
    suffix. The file name carries it instead: `nomi-1.0.1-staging2-macos.dmg`.
  - Native versions start at 1.0.0, which satisfies jpackage's MAJOR ≥ 1.
- **Version limits.** Minor and patch are below 100 and the staging number below 99. Desk's version
  field and the workflow's `meta` job both refuse anything else, with: "Native versions go up to
  X.99.99, with at most 98 staging builds each."
- **Secrets.**
  - Plain repository secrets, as the existing `STAGING_*` secrets are. No GitHub Environment is
    needed: desk's approvals are the production gate.
  - You add `STAGING_NATIVE_API_URL` and `NATIVE_API_URL`. The first real run waits on them.
- **PR CI without a URL.**
  - `native.yml` passes `STAGING_NATIVE_API_URL` when the secret is available.
  - When it isn't (a fork PR), it passes `https://unset.invalid`, so the PR desktop packaging and https
    checks still pass. Nothing ships from PR builds.
- **Release notes.**
  - `release-notes.sh` gains native modes, whose `generate-notes` call uses the previous `native-v`
    tag.
  - Platform modes' patterns start with `^v`, so frontend-new's `RELEASE_NOTES` never picks up native
    releases.
