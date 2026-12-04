# Native phone fixes (after phase 3) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task.

**Goal:** Close six gaps the owner found between the native phone app and frontend-new after phase 3 (PR #390).

**Architecture:** Each task is a vertical slice. Where native lacks the data, the Rust SDK (`rust/crates/nomi-sdk`) gets the call that frontend-new already makes to the backend. Then the Kotlin repository/view model in `native/shared` exposes it, and the design system (`native/shared/designsystem/ds/…`) draws it after the web component.

**Tech Stack:** Compose Multiplatform 1.12.2, KMP, Koin, Roborazzi; Rust nomi-sdk with UniFFI bindings.

**Spec:** the owner's report of 2026-12-01 (six bullets), with frontend-new as the visual and behavioural reference. `docs/superpowers/specs/2026-11-27-native-pen-design-system-design.md` still binds the look.

## Global Constraints

- Copy comes from `frontend-new/messages/en.json`, as literals with a `// en_key` comment (native has no i18n). Copy that doesn't exist there is native copy: keep it short, and list it in your report so it can be flagged to the owner.
- Use `Ds`, `DsShapes`, `DsText`, `DsHitArea`, `NomiPen*` tokens. No new Material 3 usage. Use named consts for every numeric literal.
- Don't call `String.format` in commonMain (it breaks iOS); use `ai.nomi.core.fill`.
- Use real Indonesian content in previews and fixtures (Budi Santoso, `Rp 249.000`, `26 Jul 2026`).
- Gated UI files are written through the shell (e.g. `cat > file <<'EOF'` or `python3`), under the 2026-12-01 bypass-log entry.
- Commits follow Conventional Commits, with no AI attribution of any kind. Never use bare `git stash`.
- Full check (from `native/`): `./gradlew desktopTest testAndroidHostTest :desktopApp:test compileKotlinIosSimulatorArm64 --continue`. A Rust change also needs `cargo test -p nomi-sdk`, `cargo fmt --check` and `cargo clippy -p nomi-sdk -- -D warnings` (from `rust/`). Regenerate the bindings the way the repo does it (see `native/` or `rust/` scripts).
- Record snapshots only via `./gradlew :shared:<module>:recordRoborazziDesktop` (designsystem, app).

## Review Focus

- A chat that moves into or out of a project after the first sync: the Chats list follows on the next refresh.
- A code block of exactly the threshold length: it is not folded and shows no toggle.
- An upload that fails or is cancelled: the chip says so, Send isn't blocked forever, and the file can be removed.
- A profile with no activity yet: there is no streak; it shows the web's "none" line, not 0-day noise or a crash.
- An account with a single workspace, or whose workspace list fails to load: the header still draws, with no dead chip.

---

### Task 1: Chats list hides project chats
- Rust SDK: carry the session summary's `project_id` (backend `GET /api/sessions`; field name `project_id`) into the SDK session row and its local store, with a migration of the local DB, and expose it in the binding.
- Kotlin: `Session` (native/shared/data/.../Models.kt) gains `projectId: String?`. The Chats list (`ChatsViewModel` / `SessionRepository.observeAll`) leaves out sessions with a project id, like `frontend-new/src/routes/(app)/chats/+page.svelte:43`.
- Tests: an SDK parse/store test for `project_id`; a ChatsViewModel (or repository) test where a project chat is absent from the list and a plain chat is present.

### Task 2: Code blocks start folded
- `CodeBlock` in `ds/chat/Rich.kt`: a block longer than `CODE_FOLDED_LINES = 8` lines starts folded, showing only its first 8 lines. A footer toggle reads "Show all {n} lines" when folded and "Show less" when open (native copy: en.json has no key). Copy always copies the whole code. A block of 8 lines or fewer shows no toggle.
- Tests: folded by default; the toggle opens it; exactly 8 lines shows no toggle; Copy copies the full code while folded. Re-record the affected snapshots.

### Task 3: Composer attaches files
- Rust SDK: `upload_attachment(name, mime, bytes, kind?) -> AttachmentRef {id, name, kind, mime, size}` is `POST /api/attachments`. The raw bytes are the body and the name is %-encoded in `X-File-Name`, exactly as frontend-new's `/attachments` proxy forwards it (read `frontend-new/src/routes/(app)/attachments/+server.ts` and `ws-proxy/upload-proxy.js` for the headers and the response). `discard_attachment(id)` is `DELETE`, if the backend has it.
- Kotlin: a multiplatform file picker (Android, iOS, desktop). Prefer a library already in `native/gradle/libs.versions.toml`; else expect/actual. The chat composer and the phone composer pass `onAttach`. Picked files upload at once and show as chips after `frontend-new/src/lib/ds/chat/AttachmentChip.svelte` (uploading with progress or a spinner, ready, failed; X removes). Send waits until every chip is ready or removed. The sent message carries the `<attachment id= name= kind= mime= size=/>` tags the way ChatView.svelte (~line 448) builds them; native's `Attachments.kt` already parses these.
- Copy: `attach_file`, `attach_remove`, and the `files_*` keys.
- Tests: the upload request shape (SDK); the composer view-model flow (picked → uploading → ready → message text carries the tag; failed → removable; Send blocked while uploading).

### Task 4: General settings lose Home layout, Navigation drawer and Pinned features
- Remove those sections from `feature/settings/SettingsScreen.kt`, and delete `HomeLayoutPicker.kt`, `DrawerCustomizer.kt` and their tests where nothing else uses them. Leave the stored preferences and `AppearanceRepository` alone: other code may still read the defaults.
- Tests: a settings screen test asserting the three are gone and Appearance, Companion, Integrations and About remain.

### Task 5: Profile shows the overview and the daily streak
- Rust SDK: `Profile` gains the backend's `stats` and `activity` from `GET /api/profile` (see `backend/crates/nomi-server/src/routes/profile.rs` `ProfileResponse`/`ProfileStats`/`ProfileDayActivity`; keep fields optional with defaults).
- Kotlin and the design system: draw what frontend-new's phone profile page draws (`frontend-new/src/routes/(app)/settings/profile/+page.svelte`, about lines 300-360): the stat strip (`StatStrip.svelte`, `statTiles()` in `src/lib/settings/profile.ts`) and the 13-week `PhoneActivity.svelte` with its streak lines. Use the web's order, copy keys (`profile_*`) and number formatting.
- Tests: tiles from real stats; the no-activity state; heatmap cells from the activity (13 weeks). Add snapshots for populated and empty profiles.

### Task 6: Projects app bar has the workspace dropdown
- Rust SDK: `list_workspaces()` is `GET /api/orgs`, returning `{id, name, meta}` and which one is chosen for projects. `choose_project_workspace(org_id)` is the backend route behind frontend-new's `PUT /preferences/project-org`; find it in `backend/crates/nomi-server/src/app.rs`.
- Kotlin: a repository and view-model state. `PhoneProjectsScreen` passes the chosen workspace's name (`projects_phone_workspace`) and `onWorkspace`. That opens a bottom sheet after the web's (title `projects_phone_workspaces`, body `projects_phone_workspaces_body`, the `PhoneWorkspaceList` rows with the chosen one marked). Choosing calls the SDK, refreshes the project list, and toasts `workspace_chosen` (or `workspace_choose_failed`). The web's "Create a workspace" and "Workspace settings & members" links are left out, because native has no workspace settings pages yet.
- The chip is hidden when the list is empty or fails to load.
- Tests: the SDK request shapes; the view model (the chosen name, choose → refresh plus toast, failure → toast, empty → no chip); a sheet snapshot.
