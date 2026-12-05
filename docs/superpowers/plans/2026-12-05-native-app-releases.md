# Native App Releases Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Desk releases the native apps on their own `native-v…` tags. A new workflow builds the
desktop, Android and iOS apps for that tag and attaches them to its GitHub release. The apps' backend
URL comes from secrets, never the repo.

**Architecture:**
- The backend URL becomes a Gradle property or environment variable that nothing in the repo sets.
- `native-release.yml` turns a `native-v` tag into a version, a version code and an environment, then
  builds every platform against that environment's secret and uploads the files.
- Desk gains a `category` on releases. Native drafts take their version from a field instead of the
  branch name.

**Tech Stack:**
- Gradle Kotlin DSL (KMP, Compose Desktop, Android), Xcode/xcodegen
- GitHub Actions, bash
- SvelteKit 2 + Svelte 5 runes, `postgres`, vitest

**Spec:** `docs/superpowers/specs/2026-12-05-native-app-releases-design.md`

## Global Constraints

- **Tags:**
  - native staging `native-vX.Y.Z-stagingN`, native production `native-vX.Y.Z`
  - platform tags (`vX.Y.Z[-stagingN]`) are untouched
- **Secrets:**
  - `STAGING_NATIVE_API_URL` (staging) and `NATIVE_API_URL` (production)
  - never echo them, and never write a backend URL in any committed file
- **URL sources, in order:** the Gradle property `nomi.apiUrl`, then the environment variable
  `NOMI_API_URL`. Release builds need `https://`. Missing-URL message, verbatim:
  "Set nomi.apiUrl (an https URL) in ~/.gradle/gradle.properties or pass -Pnomi.apiUrl=…"
- **Version code:** `major*1000000 + minor*10000 + patch*100 + (stagingN for staging, 99 for production)`
  - limits: minor ≤ 99, patch ≤ 99, 1 ≤ stagingN ≤ 98
  - refusal copy, verbatim: "Native versions go up to X.99.99, with at most 98 staging builds each."
- **Artifact names:** `nomi-<X.Y.Z>[-stagingN]-<platform>.<ext>`, where platform is `macos`, `linux`,
  `windows`, `android` or `ios`.
- **GitHub release flags:**
  - native releases: `make_latest: false` always
  - native staging: `prerelease: true`
- **PR CI URL fallback:** `https://unset.invalid`
- **Desk rules:**
  - no code comments (the `no-comments` skill runs before every commit)
  - real Indonesian content in fixtures
  - five states per surface
- **Commits:** Conventional Commits, no AI attribution.

## Review Focus

- **A native tag must start only `native-release.yml`.** Platform parsing in desk must ignore native
  tags, so `native-v1.0.0` never becomes a platform suggestion or a platform previous tag. Pinned in
  Task 3.
- **The URL must leave no trace.** A missing secret on a tag build must fail the build with the
  verbatim message, not ship an app pointed at nothing. Pinned in Tasks 1 and 2.
- **Version overflow.** `1.0.100`, or a 99th staging build, must be refused in desk before tagging and
  in the workflow's meta step. Pinned in Tasks 2 and 3.
- **A second native draft for the same version and environment** returns the unfinished draft. It
  never inserts a duplicate tag. Pinned in Task 4.
- **Assets before the run finishes:** the pipeline view shows no files until the release has assets.
  It never shows an error. Pinned in Task 4.

---

### Task 1: Backend URL out of the repo

**Files:**
- Modify: `native/gradle.properties`: delete `nomi.apiUrl=…`, and replace its comment with where the URL
  comes from now.
- Create: `native/build-logic/convention/src/main/kotlin/ApiUrl.kt`
- Modify: `native/shared/network/build.gradle.kts`, `native/androidApp/build.gradle.kts`,
  `native/desktopApp/build.gradle.kts`
- Modify: `native/iosApp/project.yml`, then regenerate `native/iosApp/iosApp.xcodeproj` with
  `xcodegen generate`
- Modify: `.github/workflows/native.yml`

**Interfaces:**
- Produces:
  - `fun Project.nomiApiUrl(): Provider<String>`: the trimmed `nomi.apiUrl` Gradle property, else
    `NOMI_API_URL`, else empty.
  - `fun Project.requireHttpsApiUrl(): String`: throws `GradleException` with the verbatim message when
    the URL isn't `https://`.
- Consumed by Task 2: CI provides the URL by setting `NOMI_API_URL` in a step's env.

- [ ] **Step 1: Write the helpers.** Put `nomiApiUrl()` and `requireHttpsApiUrl()` in `ApiUrl.kt`, using
  `providers.gradleProperty("nomi.apiUrl").orElse(providers.environmentVariable("NOMI_API_URL")).orElse("")`.
- [ ] **Step 2: Shared network.** `generateHostedApi` uses `nomiApiUrl()`.
  - An empty value generates `HOSTED_API_URL = ""` instead of failing.
  - A non-empty value still must be http(s).
  - The generated header comment is removed.
- [ ] **Step 3: Android.**
  - `hostedBackendUrl` and `releaseApiUrl` derive from `nomiApiUrl()`. Keep the `nomi.apiUrl.release`
    and `nomi.apiUrl.debug` overrides.
  - When a release task is requested, call `requireHttpsApiUrl()` (or check `releaseApiUrl` with the
    same message).
  - The release buildType gets `signingConfig = signingConfigs.getByName("debug")`, so CI's
    `assembleRelease` produces an installable APK.
- [ ] **Step 4: Desktop.** When any requested task name starts with `package`, call
  `requireHttpsApiUrl()` at configuration time.
- [ ] **Step 5: iOS.**
  - The "Require an https backend for release" script reads `URL="${NOMI_API_URL:-$(cd "$SRCROOT/.." && ./gradlew -q :shared:network:printApiUrl)}"`.
  - Add a `printApiUrl` task to `shared/network` that prints `nomiApiUrl()`.
  - Use the verbatim error message.
  - Regenerate the xcodeproj.
- [ ] **Step 6: PR CI.**
  - In `native.yml`, set this at job level on `test`, `ios`, `android` and `desktop`:
    `env: NOMI_API_URL: ${{ secrets.STAGING_NATIVE_API_URL || 'https://unset.invalid' }}`.
  - Add `workflow_call:` to its `on:`.
- [ ] **Step 7: Verify.** From `native/`, with no URL in `~/.gradle/gradle.properties`:
  - `./gradlew :androidApp:assembleRelease --dry-run` fails with the verbatim message.
  - `NOMI_API_URL=https://api.example.test ./gradlew :androidApp:assembleRelease --dry-run` succeeds.
  - `./gradlew :shared:network:generateHostedApi` succeeds and generates `""`.
  - `./gradlew desktopTest` passes.
  - `git grep -n 'api-staging.nomi.build\|api.nomi.build' -- native .github` prints nothing.
- [ ] **Step 8: Commit.** Commit as `build(native): read the backend URL from a property or NOMI_API_URL, never the repo`.

### Task 2: `native-release.yml`

**Files:**
- Create: `.github/scripts/native-version.sh`, `.github/scripts/native-version.test.sh`
- Create: `.github/workflows/native-release.yml`
- Modify: `.github/scripts/release-notes.sh`

**Interfaces:**
- Consumes: Task 1 (`NOMI_API_URL` env, `native.yml` `workflow_call`).
- Produces:
  - `native-version.sh <tag>` writes `version=`, `code=`, `environment=` (`staging|production`) and
    `suffix=` (`-stagingN` or empty) to `$GITHUB_OUTPUT`, or stdout when that is unset.
  - It exits 1 with the overflow message, or with `not a native tag: <tag>`.
  - Workflow `name: Native Release`. Desk (Task 4) finds its run by tag, as it does today.

- [ ] **Step 1: Write the failing test.** `native-version.test.sh` asserts:
  - `native-v1.0.1-staging2` → `version=1.0.1 code=1000102 environment=staging suffix=-staging2`
  - `native-v1.2.3` → `code=1020399 environment=production suffix=`
  - `native-v1.0.100` exits 1
  - `native-v1.0.0-staging99` exits 1
  - `v1.0.0` exits 1
- [ ] **Step 2: Run it.** `bash .github/scripts/native-version.test.sh` fails (the script is missing).
- [ ] **Step 3: Implement `native-version.sh`.**
- [ ] **Step 4: Run it again.** `bash .github/scripts/native-version.test.sh` prints all ok.
- [ ] **Step 5: `release-notes.sh` native modes.**
  - Environments `native-staging` (`^native-v[0-9]+\.[0-9]+\.[0-9]+-staging[0-9]*$`) and
    `native-production` (`^native-v[0-9]+\.[0-9]+\.[0-9]+$`).
  - Both create with `--latest=false`, and native-staging also with `--prerelease`.
  - Skip step 2 (frontend notes output) for native modes.
- [ ] **Step 6: Write the workflow.** `native-release.yml`:
  - **Trigger:** `on: push: tags: ['native-v*.*.*']`, with `permissions: contents: read` at the top.
  - **`meta`:** runs `native-version.sh "${{ github.ref_name }}"` and exposes its outputs.
  - **`tests`:** `uses: ./.github/workflows/native.yml`.
  - **Build jobs:** `android`, `desktop` (matrix ubuntu/macos/windows) and `ios`, each
    `needs: [meta, tests]`.
    - Env: `NOMI_API_URL: ${{ needs.meta.outputs.environment == 'production' && secrets.NATIVE_API_URL || secrets.STAGING_NATIVE_API_URL }}`.
    - First step: fail with the verbatim missing-URL message when it's empty.
    - Gradle builds pass `-Pnomi.versionName=${{ needs.meta.outputs.version }} -Pnomi.versionCode=${{ needs.meta.outputs.code }}`.
    - The setup steps are copied from `native.yml`'s matching jobs.
    - Each job uploads one artifact, already renamed per Global Constraints.
  - **iOS:**
    - Run `xcodebuild archive` with `-sdk iphoneos -configuration Release CODE_SIGNING_ALLOWED=NO`,
      plus `MARKETING_VERSION` and `CURRENT_PROJECT_VERSION` from meta. The Rust target is
      `aarch64-apple-ios`.
    - Zip `Payload/Nomi.app` as the `.ipa`.
  - **`publish`:** `needs` every build, with `permissions: contents: write`.
    - Downloads all artifacts.
    - Runs `release-notes.sh "$TAG" native-<environment>`, so the release exists.
    - Runs `gh release upload "$TAG" files… --clobber`.
- [ ] **Step 7: Verify.**
  - `actionlint .github/workflows/native-release.yml .github/workflows/native.yml` reports nothing.
    Install it with `brew install actionlint` if it's missing.
  - `bash -n .github/scripts/release-notes.sh` succeeds.
- [ ] **Step 8: Commit.** Commit as `ci(native): build and attach every native app to native-v tags`.

### Task 3: Native versions in desk's domain

**Files:**
- Modify: `desk/src/lib/domain/semver.ts`, `desk/src/lib/domain/semver.test.ts`

**Interfaces:**
- Produces:
  - `type Environment = 'staging' | 'production'`
  - `parseNativeTag(name: string): ParsedTag | null`
  - `nativeTagFor(env: Environment, v: Version, tags: string[]): { tag: string; available: boolean }`
  - `previousNativeTag(tag: string, tags: string[]): string | null`
  - `nativeVersionSuggestions(env: Environment, tags: string[]): string[]`
  - `nativeVersionProblem(v: Version, stagingN?: number): string | null`, which returns the verbatim
    overflow copy or null

- [ ] **Step 1: Write the failing tests.**
  - `nativeTagFor('staging', 1.0.1, ['native-v1.0.1-staging1'])` → `{ tag: 'native-v1.0.1-staging2', available: true }`
  - `nativeTagFor('production', 1.0.1, ['native-v1.0.1'])` → `available: false`
  - `nativeVersionSuggestions('staging', ['native-v1.0.0','native-v1.0.1-staging1'])` →
    `['1.0.1','1.0.2','1.1.0','2.0.0']` (unreleased staged versions first, then next patch, minor and
    major after the highest)
  - `nativeVersionSuggestions('production', same)` → `['1.0.1']`
  - With no native tags, staging suggests `['1.0.0','1.0.1','1.1.0','2.0.0']`. 1.0.0 is the starting
    native version.
  - `previousNativeTag('native-v1.0.1-staging2', ['native-v1.0.1-staging1','v0.1.33-staging1'])` → `'native-v1.0.1-staging1'`
  - `parseTag('native-v1.0.0')` → null
  - `branchSuggestions('staging', ['native-v9.0.0','v0.1.33'], [])[0]` → `'0.1.34'`
  - `nativeVersionProblem({1,0,100})` returns the copy, and `nativeVersionProblem({1,0,1}, 99)` returns
    it too.
- [ ] **Step 2: Run them.** `cd desk && npx vitest run src/lib/domain/semver.test.ts` fails.
- [ ] **Step 3: Implement.** Platform `parseTag` already rejects `native-` because of its `^v` anchor;
  keep that. Share the staging/production split with the platform helpers.
- [ ] **Step 4: Run them again.** Same command; everything passes.
- [ ] **Step 5: Commit.** Commit as `feat(desk): native app version and tag rules`.

### Task 4: Native releases on the server

**Files:**
- Create: `desk/migrations/005_release_category.sql`, which adds
  `category text NOT NULL DEFAULT 'platform' CHECK (category IN ('platform','native'))`
- Modify:
  - `desk/src/lib/domain/types.ts`: `Release.category: 'platform' | 'native'`, and
    `ReleaseAsset = { name: string; size: number; url: string }`
  - `desk/src/lib/server/github.ts`: `upsertRelease(tag, notes, environment, category)`, and
    `releaseAssets(tag): Promise<ReleaseAsset[]>`, which returns `[]` on 404
  - `desk/src/lib/server/releases.ts`, `desk/src/lib/server/validate.ts`
  - `desk/src/routes/api/releases/+server.ts`
  - `desk/src/routes/api/releases/[id]/pipeline/+server.ts`
- Create: `desk/src/routes/api/releases/native-versions/+server.ts`
- Test: `desk/src/lib/server/releases.db.test.ts`, `desk/src/lib/server/github.test.ts`,
  `desk/src/lib/server/validate.test.ts`

**Interfaces:**
- Consumes: Task 3.
- Produces:
  - `createDraft(gh, input: { category: 'platform'; branch: string } | { category: 'native'; branch: string; version: string }, user)`
    - Native: the environment comes from the branch kind, the tag from `nativeTagFor`, and the previous
      tag from `previousNativeTag`.
    - It refuses with `nativeVersionProblem` copy, or with "native-vX.Y.Z is already released.".
    - An unfinished draft is resumed by the same tag, not by the branch.
  - `nativeVersionOptions(gh, env): Promise<string[]>`, behind `GET /api/releases/native-versions?environment=staging|production` → `{ suggestions }`
  - `pipeline()` returns `Pipeline & { assets: ReleaseAsset[] }`. Assets are fetched only for native
    releases whose run concluded `success`.
  - `parseDraftInput` accepts `category` (default `platform`) and, for native, requires `version`:
    "Use a version like 1.0.1."

- [ ] **Step 1: Write the failing DB tests** against the existing fake GitHub:
  - a native draft on `staging/0.1.33` with version `1.0.1` gets tag `native-v1.0.1-staging1`, staging,
    category native, and previous tag `null`
  - the same request again returns the same id
  - a native draft on `release/0.1.33` with `1.0.1` while `native-v1.0.1` exists is refused
  - native production publish needs 2 approvals from others, as platform does
  - publish calls `upsertRelease` with category `native`, and the fake records `make_latest: 'false'`
  - `pipeline` returns `assets: []` while the run is in progress, and the fake's assets after success
  - in `github.test.ts`, `releaseAssets` returns `[]` on 404
- [ ] **Step 2: Run them.** `cd desk && npm run test -- releases.db github validate` fails. The DB tests
  use `DATABASE_URL=postgres://desk@localhost:5434/desk_test`, as the existing DB tests do.
- [ ] **Step 3: Implement** the migration, types, GitHub methods, `releases.ts`, validation and the
  routes.
- [ ] **Step 4: Run them again.** Same command passes, and `npm run check` reports 0 errors.
- [ ] **Step 5: Commit.** Commit as `feat(desk): native app releases on the server`.

### Task 5: Native releases in desk's UI

**Files:**
- Modify: `desk/src/lib/ui/ReleasePanel.svelte`, `desk/src/lib/ui/Pipeline.svelte`,
  `desk/src/routes/(app)/releases/+page.svelte`, `desk/src/routes/(app)/releases/[id]/+page.svelte`,
  `desk/README.md`, `CLAUDE.md`, `AGENTS.md`
- Test: the component and unit tests next to the files, following the patterns already in `desk/src/lib/ui`

**Interfaces:**
- Consumes: Task 4's API.

- [ ] **Step 1: Write the failing tests.**
  - ReleasePanel shows a "Platform | Native app" segmented toggle, defaulting to Platform.
  - Choosing Native app shows a "Version" field whose options come from
    `/api/releases/native-versions?environment=` for the chosen branch's environment. It shows the tag
    preview, e.g. `native-v1.0.1-staging1`.
  - It posts `{ category: 'native', branch, version }`.
  - The list row shows a "Native app" pill for native releases.
  - Pipeline shows a "Files" list (name, size, download link) when `assets.length > 0`.
  - Pipeline's waiting copy is "Looking for the Native Release run for native-v1.0.1-staging1…".
  - The empty state on Native shows "No native releases yet."
- [ ] **Step 2: Run them.** `cd desk && npm run test` fails.
- [ ] **Step 3: Implement.** Keep the existing loading, error and mobile treatment. The toggle and
  version field stack on mobile.
- [ ] **Step 4: Run them again.** `npm run test` and `npm run check` pass, and `npm run build` succeeds.
- [ ] **Step 5: Docs.**
  - The desk README gets a "Native app releases" paragraph: tags, secrets, and the local
    `~/.gradle/gradle.properties` line.
  - The "Deploys come from tags" bullet in CLAUDE.md and AGENTS.md gains: a native release tags
    `native-vX.Y.Z-stagingN` / `native-vX.Y.Z` and runs `native-release.yml`.
- [ ] **Step 6: Commit.** Commit as `feat(desk): release the native apps from desk`.
