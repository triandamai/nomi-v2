# Native Pen Phase 3 — Phone Shell, Home, Projects, You and Profile

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** On a phone (coarse pointer, or a window narrower than 768dp), the native apps look like frontend-new's phone pages: the five-tab bar, Home, Projects (list and a project), You, and Profile.

**Architecture:**
- Each web phone component gets a Compose composable with the same name, drawn only through `Ds`, `DsShapes` and `NomiPen*` and the existing `ds/` components.
- Each component's cases in the web's `*.svelte.test.ts` are mirrored as desktop tests.
- The app shell and the screens switch to a phone branch, chosen by the same check chat uses (`chatIsPhone()`: `NomiTheme.coarsePointer` or a window narrower than 768dp). The desktop layout doesn't change.

**Tech Stack:** Kotlin Multiplatform with Compose Multiplatform 1.12.2, Compose UI tests, Roborazzi desktop snapshots, and Koin.

**Spec:** `docs/superpowers/specs/2026-11-27-native-pen-design-system-design.md` ("Phases", phase 3, and "Screens"). The owner asked on 2026-11-30: "for small screen … the home screen, the bottom nav, the project view, setting, profile screen … make the ui look exact same with frontend-new".

## Global Constraints

- **Sources.** The web page and component are the source of truth:
  - shell: `frontend-new/src/routes/(app)/+layout.svelte` and `frontend-new/src/lib/ds/shells/AppShell.svelte`
  - home: `(app)/+page.svelte`, the `phone.current` branch
  - projects: `(app)/projects/+page.svelte`, the `phone.current` branches
  - You: `(app)/settings/+page.svelte`
  - profile: `(app)/settings/profile/+page.svelte`, the `phone.current` branch
  - components: `frontend-new/src/lib/ds/**/Phone*.svelte`, `chrome/{TabBar,LargeTitle,PhoneBackBar,ThemePickerButton}.svelte`
- **Measures.** Read each component's sizes, paddings and type roles from its Svelte classes, at 1 Tailwind unit = 4dp.
- **Naming.** Composable names match the Svelte names. Parameters are the Svelte props with the same names:
  - callbacks and `href`s become `(…) -> Unit`
  - snippets become `@Composable () -> Unit`
- **Files.** New phone components live under `native/shared/designsystem/src/commonMain/kotlin/ai/nomi/designsystem/ds/`, one file per web folder:
  - `mobile/PhoneChrome.kt` (TabBar, LargeTitle, PhoneBackBar, ThemePickerButton)
  - `thread/PhoneHome.kt`
  - `projects/PhoneProjects.kt` (split past about 800 lines)
  - `settings/PhoneSettings.kt`
  - `profile/PhoneProfile.kt`
- **Styling.**
  - Only `Ds`, `DsShapes` and `NomiPen*`. No `MaterialTheme`, M3 `Text`, `Button`, `IconButton`, `NavigationBar` or `HorizontalDivider` in new or redrawn code.
  - Every numeric literal is a named const.
  - Touch targets are at least 44dp on a coarse pointer (`targetHeight()`, `DsHitArea`).
- **Copy.** Copy comes from `frontend-new/messages/en.json`. Never invent copy.
- **Missing data.** When native lacks the data or an API for something, the control is left out. It's taken as a nullable callback or an empty list and drawn only when present. Never draw a control that does nothing.
- **Real content.** Fixtures and snapshots use Indonesian context (Budi Santoso, `Rp 249.000`, `26 Jul 2026`).
- **Tests.** Each relevant web `it(...)` becomes one `@Test`. Use the helpers in `designsystem/src/desktopTest/.../ds/DsTestKit.kt`.
- **Snapshots.** Record only with `./gradlew :shared:<module>:recordRoborazziDesktop`.
- **UI hook.** Gated UI files are written through the shell under the 2026-11-30 entry in `docs/ux/bypass-log.md`.
- **Commits.** Conventional Commits, with no AI attribution of any kind.
- **Desktop.** The desktop layout (a window 768dp and up with a fine pointer) is unchanged.

Test commands (run from `native/`):
- DS: `./gradlew :shared:designsystem:desktopTest --tests '<class>'`
- App: `./gradlew :shared:app:desktopTest`
- Full: `./gradlew desktopTest testAndroidHostTest :desktopApp:test compileKotlinIosSimulatorArm64 --continue`

## Decisions (owner's earlier answers, and rulings)

- **Native-only screens stay** (owner, phase plan): Money, Reminders and Memory.
  - On a phone they're reached from You, since the web's five tabs don't include them.
  - Memory and Connections go in their web groups (AI and Workspace).
  - Money and Reminders go in a "Life" group, using the label native's sidebar already uses.
- **Home on a phone is the web's.** Hero, starters and the ask card pinned at the foot. The native status cards stay on desktop only.
- **Phone tabs:** Home, Chats, Projects, Inbox (Notifications) and You (Settings), in that order, with the web's labels (`nav_home`, `nav_chats`, `nav_projects`, `nav_inbox`, `nav_you`).
  - The bar hides inside a chat, a new chat, an open project and Profile, as on the web.
- **No drawer and no "nomi" top bar on a phone.** Every tab screen draws its own `LargeTitle`.
- **General:** on a phone, You's "General" row opens the existing native settings screen, unchanged here; it's redrawn in phase 4. Crew, Models, Plan and Workspaces have no native screen yet, so their rows are left out (Missing data).

## Review Focus

1. **Rotating or resizing across 768dp.** Desktop and the phone shell swap cleanly, and the back stack is kept. Task 2: a test resizes the window width while on Projects and checks the route survives.
2. **The keyboard open on phone Home.** The ask card stays above the keyboard and the tab bar (`imePadding`). Task 3: a test checks that the ask card's bottom is at or above the tab bar's top.
3. **A long project or person name.** It ellipsizes on one line and never pushes the trailing chevron or meta off-screen. Tasks 4 and 6: a test with an 80-character name checks the trailing node is still displayed.
4. **No projects, a failed load, loading.** The phone list shows the web's empty, error and loading states. Task 4: one test each.
5. **Dark mode.** Every phone surface uses the dark pen colours. Task 8: dark snapshots, plus a pixel check on the tab bar ground.

---

### Task 1: Phone chrome components

**Files:** Create `designsystem/.../ds/mobile/PhoneChrome.kt`, and test `designsystem/src/desktopTest/.../ds/mobile/PhoneChromeTest.kt`.

**Produces:**
- `data class Tab(val key: Any, val label: String, val icon: NomiGlyph, val current: Boolean = false)`
- `TabBar(label: String, tabs: List<Tab>, onSelect: (Tab) -> Unit, modifier)`: 50 tall over a top stroke, five equal tabs; a 22 icon over a micro label, 3 apart; text-3, and the current tab text with SemiBold; `navigationBarsPadding`.
- `LargeTitle(title: String, modifier, trailing: (@Composable () -> Unit)? = null)`
- `PhoneBackBar(label: String, onBack: () -> Unit, modifier, trailing: (@Composable () -> Unit)? = null)`, ported from `chrome/PhoneBackBar.svelte`
- `ThemePickerButton(mode: String, onSelectMode: (String) -> Unit)`, ported from `chrome/ThemePickerButton.svelte`. Its modes are native's existing `system`/`light`/`dark`.

- [ ] Mirror the TabBar, LargeTitle and PhoneBackBar cases in `chrome/phone.svelte.test.ts` and `chrome/themePicker.svelte.test.ts` as failing tests (selected semantics on the current tab, labels, colours of current vs other, 44dp targets on a coarse pointer).
- [ ] Implement until they pass, then commit `feat(designsystem): phone tab bar, large title and back bar`.

### Task 2: Phone shell

**Files:** Modify `app/.../NomiApp.kt`, `app/.../nav/{NomiRoutes.kt,BackStack.kt}`, and the Chats and Notifications screens' phone headers. Test `app/src/desktopTest/.../PhoneShellTest.kt`.

**Consumes:** Task 1.

- [ ] Failing tests:
  - a phone window shows the TabBar with the five tabs in order, and no drawer button or wordmark;
  - selecting Projects shows Projects;
  - an open Chat hides the TabBar;
  - a 1024dp window with a fine pointer shows the sidebar and no TabBar;
  - resizing from phone to desktop on Projects keeps Projects (Review Focus 1).
- [ ] Implement:
  - On a phone, drop the top bar and the `ModalNavigationDrawer`, and put the `TabBar` under the content.
  - Add `Notifications` to `TopLevelRoutes`.
  - Chats and Inbox draw a `LargeTitle` (`nav_chats`, `nav_inbox`) on a phone in place of their current header.
  - The tab bar hides on `Chat`, `NewChat`, an open project and `Profile`.
  - Keep the snackbar above the tab bar.
- [ ] Commit `feat(app): phone tab bar shell`.

### Task 3: Phone Home

**Files:** Create `designsystem/.../ds/thread/PhoneHome.kt` (`PhoneHomeHero`, `PhoneAskCard`) and its test. Modify `feature/home/.../HomeScreen.kt`. Test `feature/home/src/desktopTest/.../PhoneHomeTest.kt`.

- [ ] Mirror `thread/PhoneHomeHero` and `PhoneAskCard` cases from the web's thread tests, as failing tests.
- [ ] Implement them: the fading grid, Nomi and the greeting, and the ask card with to-chip, model chip, + and send. To, model and + are nullable and left out without data.
- [ ] Home's phone branch: hero and `Starters` centred, and the ask card pinned at the foot with `imePadding`. A failing test checks that the ask card sits above the tab bar (Review Focus 2), and that sending starts a chat through the existing view model.
- [ ] Commit `feat(home): phone home after frontend-new`.

### Task 4: Phone Projects list

**Files:** Create `designsystem/.../ds/projects/PhoneProjects.kt` (`PhoneProjectsHeader`, `PhoneProjectSearch`, `PhoneFilters`, `PhoneList`, `PhoneListRow`, `PhoneProjectEmpty`, `PhoneProjectMenu`, `PhoneWorkspaceList` if native has workspaces) and its tests. Modify `app/.../screens/projects/ProjectsScreen.kt`.

- [ ] Mirror the list, header, filters, search, empty and menu cases from `projects/phoneFidelity.svelte.test.ts`, `phoneSheets.svelte.test.ts` and `states.svelte.test.ts` (phone cases), as failing tests. Include:
  - the 80-character name (Review Focus 3);
  - empty, error and loading (Review Focus 4).
- [ ] Implement, and switch `ProjectsScreen`'s phone branch to the web's layout.
- [ ] Commit `feat(projects): phone projects list after frontend-new`.

### Task 5: Phone project detail

**Files:** Add to `ds/projects/` `PhoneProjectDetail`, `PhoneAskBar`, `PhoneTile` and `PhoneNote`. Modify the project opening on a phone in `ProjectsScreen.kt`/`ProjectWorkspaceScreen.kt`.

- [ ] Mirror the detail cases in `phoneFidelity`/`page` tests as failing tests.
- [ ] Implement. On a phone, opening a project shows `PhoneProjectDetail` (its back returns to the list, and the tab bar is hidden). Its tiles open the existing workspace tools.
- [ ] Commit `feat(projects): phone project detail after frontend-new`.

### Task 6: You tab

**Files:** Create `designsystem/.../ds/settings/PhoneSettings.kt` (`PhonePerson`, `PhonePlanCard`, `PhoneSettingsGroup`, `SettingsRow`) and its tests. Create `app/.../screens/you/YouScreen.kt`. On a phone, the Settings tab entry shows You.

- [ ] Mirror `settings/phoneYou.svelte.test.ts` and `phoneSettings.svelte.test.ts` as failing tests, including the long name (Review Focus 3).
- [ ] Implement You as the web draws it:
  - `LargeTitle(nav_you)` with ThemePickerButton;
  - PhonePerson (opens Profile);
  - PhonePlanCard from the usage brief (opens nothing until Plan exists: no link);
  - the groups (see Decisions);
  - Log out (`settings_logout`), which signs out.
- [ ] Commit `feat(settings): phone You tab after frontend-new`.

### Task 7: Profile on a phone

**Files:** Create `designsystem/.../ds/profile/PhoneProfile.kt` (`PhoneProfileHeader`, `PhoneActivity` if data exists) and `ds/settings/PhoneFormScreen`. Add a `Profile` route and `app/.../screens/profile/ProfileScreen.kt` (+ view model). Add the network call the web uses to save a field (`frontend-new/src/lib/adapters` / `settings/profile/+page.server.ts`).

- [ ] Mirror `profile/phoneProfile.svelte.test.ts` and `settings/phoneYou` profile cases as failing tests.
- [ ] Implement the web's phone Profile: PhoneBackBar to You, the header (name, handle, photo where upload exists, otherwise no photo button), and the groups of fields. A field opens PhoneFormScreen with Save (`profile_save`). Saving name and username goes through the backend's profile update. Leave out the parts with no native data (activity, showcase) unless the API already returns them.
- [ ] Commit `feat(settings): phone profile after frontend-new`.

### Task 8: Gallery, snapshots, dark mode

- [ ] Add a "Phone" sheet to the gallery with each new component, light and dark.
- [ ] Add 375×812 phone snapshots of Home, Projects (list, empty, detail), You and Profile, light and dark, in `:shared:app`.
- [ ] Add a pixel check that the tab bar ground is the dark `bg` in dark mode (Review Focus 5).
- [ ] Run the full command green.
- [ ] Commit `test(native): phone screen snapshots`.
