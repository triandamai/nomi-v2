# Native Pen Phase 2 — Chat Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Native chat (a chat, and a new chat) looks and behaves like frontend-new's chat pages, built from Compose ports of the web's chat, conversation and thread components.

**Architecture:** Each web component gets a Compose composable with the same name, drawn only through the phase 1 `Ds` facade and `ds/` components. Each web `*.svelte.test.ts` is mirrored case by case as a desktop test. The chat screens then swap their Material pieces for these composables. View models and repositories stay as they are, except for a new `NewChatViewModel`.

**Tech Stack:** Kotlin Multiplatform with Compose Multiplatform 1.12.2, Compose UI tests (`createComposeRule`), Roborazzi desktop snapshots, and Koin.

**Spec:** `docs/superpowers/specs/2026-11-27-native-pen-design-system-design.md` (sections "Phases" and "Screens").

## Global Constraints

- **Sources.** The web component (`frontend-new/src/lib/ds/{chat,conversation,thread}/`) and its test are the source of truth. If code and the pen disagree, the pen wins, but the web components already match it.
- **Naming.** Composable names match the Svelte names. Parameters are the Svelte props with the same names:
  - callbacks become `(…) -> Unit`
  - snippets become `@Composable () -> Unit`
  - optional props get the web's defaults
- **Files.** One Kotlin file per web section, split once it passes about 800 lines. Thread files live in `native/shared/designsystem/src/commonMain/kotlin/ai/nomi/designsystem/ds/thread/`, package `ai.nomi.designsystem.ds.thread`.
- **Styling.**
  - Colours, type, spacing, radii and shadows come only from `Ds`, `DsShapes`, `NomiPen*`.
  - No `MaterialTheme`, M3 `Text`, `Button`, `IconButton`, `AlertDialog` or `HorizontalDivider` in new or redrawn code.
  - Every numeric literal is a named `private const val` or `private val … = N.dp`.
- **Touch.** On touch platforms, controls are at least 44dp. Use `targetHeight()` and `NomiTheme.coarsePointer`, as phase 1 does.
- **Copy.** Copy strings are the web's English strings (`frontend-new/messages/en.json`). Never invent copy.
- **Missing data.** When native has no data or platform support for something (model list, voice, file picking, upload, rename/move chat, version history, memory or sources outside content blocks), the screen leaves that control out.
  - The component still takes it as a nullable callback or an empty list. When it's `null` or empty, the control isn't drawn.
  - Never draw a control that does nothing.
- **Tests.**
  - Every web `it(...)` in the mirrored test file becomes one `@Test`, named after it in lowerCamelCase.
  - Use the helpers in `desktopTest/.../ds/DsTestKit.kt` (`pixelAt`, `pixelAtMiddle`, `assertColor` ±3/255, `textStyle()`).
  - A web case that needs a DOM-only behaviour (hover, CSS class) becomes the nearest semantic check, recorded in the ledger as a ruling.
- **Snapshots.** Record snapshots only with `./gradlew :shared:designsystem:recordRoborazziDesktop` (or `:shared:app:recordRoborazziDesktop`).
- **UI hook.** Gated UI files are written through the shell under the 2026-11-29 entry in `docs/ux/bypass-log.md`.
- **Commits.** Conventional Commits with no AI attribution of any kind: no `Co-Authored-By`, no "Generated with".
- **Not in this phase:** the design route `chat/[id]/design` waits for phase 5, and the chats list for phase 4.

Test commands (run from `native/`):
- DS: `./gradlew :shared:designsystem:desktopTest --tests '<class>'`
- Chat feature: `./gradlew :shared:feature:chat:desktopTest`
- App: `./gradlew :shared:app:desktopTest`
- Full: `./gradlew desktopTest testAndroidHostTest :desktopApp:test compileKotlinIosSimulatorArm64 --continue`

## Review Focus

1. **A very long reply (thousands of words, many code blocks) on a phone.** It should scroll smoothly and keep the reply bar reachable. Task 7 adds a test with a 200-paragraph reply that asserts the reply bar is reachable by scrolling.
2. **A send that fails, then a retry.** The pending bubble shows the failure with Retry and Discard, and retrying doesn't duplicate the message. Task 7 adds a test driving `retrySend` through `ChatContent`.
3. **Pressing send twice quickly, or sending an empty or whitespace-only draft.** At most one message goes out, and nothing goes out for blank text. Task 3 (composer) and Task 8 (new chat) each add a test.
4. **A chat opened in dark mode on a phone.** Every redrawn surface uses the dark pen colours. Task 7 adds dark phone snapshots and one dark pixel check on the composer.
5. **A data-less control.** No mic, attach, model chip, rename or move is drawn when its callback is `null`. Tasks 3 and 4 each add a test asserting the node doesn't exist.

---

### Task 1: Pin the existing chat ports with the web's tests

The ports in `ds/chat/{Controls,Decisions,Feedback,Rich,Thinking}.kt` and `ds/Conversation.kt` already exist and use `Ds`, but have no behaviour tests.

**Files:**
- Create in `native/shared/designsystem/src/desktopTest/kotlin/ai/nomi/designsystem/ds/chat/`: `ChatActionsTest.kt`, `ChatControlsTest.kt`, `ChatCrewTest.kt`, `ChatFeedbackTest.kt`, `ChatRichTest.kt`, `ChatStatesTest.kt`, `ChatThinkingTest.kt`, `ChatThreadsTest.kt`
- Create `ds/ConversationTest.kt`
- Modify the ports wherever a test exposes drift. Swap M3 `Text`/`HorizontalDivider` out of `ds/Conversation.kt`.

**Sources:** `frontend-new/src/lib/ds/chat/{actions,controls,crew,feedback,rich,states,thinking,threads}.svelte.test.ts`, `rich.test.ts`, and `conversation/conversation.svelte.test.ts`.

- [ ] Step 1: Write each test file, one `@Test` per web case.
- [ ] Step 2: Run `./gradlew :shared:designsystem:desktopTest --tests 'ai.nomi.designsystem.ds.chat.*' --tests '*ConversationTest'`. Expected: the failures are drift; list them in the ledger.
- [ ] Step 3: Fix each port until it matches its web twin.
- [ ] Step 4: Re-run. Expected: PASS. Record the DS snapshots.
- [ ] Step 5: Commit `test(designsystem): pin the chat ports to the web's checks`.

### Task 2: Reply — `ds/thread/Reply.kt`

**Interfaces — Produces:**
- `AgentReply(agent: String, …)`, `ReplyBar(…)`, `FailedReply(onRetry: (() -> Unit)?, …)`, `TurnNote(…)` and `Prose(markdown: String, modifier: Modifier = Modifier)`.
- `Prose` renders markdown through the existing `feature/chat` markdown parser.
  - Move the parser (`markdown/NomiMarkdown` parsing, not its M3 drawing) into `designsystem/ds/thread/ProseMarkdown.kt` if it lives in `feature/chat`.
  - Restyle headings, lists, quotes, inline code and code blocks to Prose's web CSS (`thread/Prose.svelte`).
  - Code blocks use `ds/chat/Rich.kt` `CodeBlock`.

**Tests:** `ds/thread/ReplyTest.kt` mirrors the reply cases of `thread/thread.svelte.test.ts` and all of `thread/overflow.svelte.test.ts`.

- [ ] Write the tests, run them (expect FAIL: unresolved), implement, run them (expect PASS), commit `feat(designsystem): port the reply pieces of the thread`.

### Task 3: Composer and chrome — `ds/thread/Composer.kt`

**Interfaces — Produces:**
- `ChatComposer(value: String, onValueChange: (String) -> Unit, onSend: () -> Unit, sending: Boolean, onStop: (() -> Unit)?, onAttach: (() -> Unit)?, onMic: (() -> Unit)?, model: String?, onModel: (() -> Unit)?, mentions: List<ComposerAgent>, …)`
- `PhoneComposer(…)` with the same data parameters
- `Starters(items: List<String>, onPick: (String) -> Unit)` and `PhoneStarters(…)`
- `ChatTopBar(title: String, onRename: ((String) -> Unit)?, onMenu: (() -> Unit)?, …)`
- `PhoneChatNavBar(title: String, onBack: () -> Unit, …)`
- Mentions reuse the phase 1 `ComposerAgent`. Keyboard picking follows `chat/mention.ts` `nextOption`; port it as `internal fun nextOption(current: Int, count: Int, key: MentionKey): Int`.

**Tests:** `ds/thread/ComposerTest.kt` mirrors the composer and top-bar cases of `thread.svelte.test.ts` and `phoneFidelity.svelte.test.ts` (composer and nav bar parts). It also adds:
- `sendIgnoresBlankDraft`: `"   "` → `onSend` is never called.
- `doubleSendSendsOnce`: two quick clicks while `sending` flips → one call.
- `noDataControlsAreAbsent`: with `onMic`, `onAttach` and `onModel` all `null`, nodes named "Voice", "Attach" and the model chip don't exist.

- [ ] Write the tests, run them (expect FAIL), implement, run them (expect PASS), commit `feat(designsystem): port the chat composer and top bars`.

### Task 4: Files — `ds/thread/Files.kt`

**Interfaces — Produces:** `ComposerFile`, `SentFiles`, `FileNote`, `FileSheetHeader`, `FileViewer`, `PhotoViewer`, `ModelFix`, `VisionModelMenu`.
- File data comes in as `ThreadFile(name: String, sizeBytes: Long, mime: String, previewUrl: String?)`.
- `FileViewer` takes `text: String?` and draws the web's "can't preview" state when it's `null`.

**Tests:** `ds/thread/FilesTest.kt` mirrors `thread/files.svelte.test.ts`. It also adds `visionMenuAbsentWithoutModels`: an empty model list means no menu node.

- [ ] Write the tests, run them (expect FAIL), implement, run them (expect PASS), commit `feat(designsystem): port the thread's file pieces`.

### Task 5: Phone flows — `ds/thread/PhoneFlows.kt`

**Interfaces — Produces:** `PhoneMessageBubble`, `PhonePendingMessage(text: String, failed: Boolean, onRetry: () -> Unit, onDiscard: () -> Unit)`, `PhoneMessageEditor`, `PhoneCrewWorking`, `PhoneCutNotice`, `PhoneDecision`, `PhoneDraftPlan`, `PhoneErrorCard`, `PhoneFlowBar`, `PhoneFormCard`, `PhoneQuickReplies`, `PhoneSupervisor`.

**Tests:** `ds/thread/PhoneFlowsTest.kt` mirrors the inline cases of `phoneFlows.svelte.test.ts` and the bubble and editor cases of `phoneFidelity.svelte.test.ts`.

- [ ] Write the tests, run them (expect FAIL), implement, run them (expect PASS), commit `feat(designsystem): port the phone chat flows`.

### Task 6: Phone sheets — `ds/thread/PhoneSheets.kt`

**Interfaces:**
- Consumes the phase 1 `DsBottomSheet`, `DsActionSheet`, `DsSheetOption` and `DsSheetTiles`.
- Produces `PhoneApprovalSheet`, `PhoneClarifySheet`, `PhoneConnectSheet`, `PhoneDislikeSheet`, `PhoneFormSheet`, `PhoneMoveSheet`, `PhoneRunSheet`, `PhoneShareSheet`, `PhoneSignedOutSheet`.
- `PhoneClarifySheet` pages with `chat/clarify.ts`'s logic, ported as `internal` functions in the same file.

**Tests:** `ds/thread/PhoneSheetsTest.kt` mirrors the sheet cases of `phoneFlows.svelte.test.ts`, plus all of `phoneControls`, `phoneConnectSheet` and `phoneMoveSheet`.

- [ ] Write the tests, run them (expect FAIL), implement, run them (expect PASS), commit `feat(designsystem): port the phone chat sheets`.

### Task 7: Redraw the chat screen

**Files:**
- Modify in `native/shared/feature/chat/src/commonMain/kotlin/ai/nomi/feature/chat/`: `ChatScreen.kt`, `ReplyActions.kt`, `ReplyActivity.kt`, `AttachmentViews.kt`, `blocks/*`, `markdown/*`
- Update `native/shared/app/src/desktopTest/.../ChatBlocksScreenshotTest.kt` and `PagesScreenshotTest.kt` snapshots.

**Interfaces:**
- Consumes Tasks 1–6.
- Keep the `ChatScreen(viewModel, modifier, onBack, embedded, placeholder)` and `ChatContent(...)` signatures and every `ChatViewModel` flow.
- The layout follows `frontend-new/src/lib/chat/ChatView.svelte`:
  - **Phone** (`NomiTheme.coarsePointer` or width < 768dp): `PhoneChatNavBar`, the Phone* bubbles and flows, then `PhoneComposer`.
  - **Desktop:** `ChatTopBar`, then `MessageUser`/`AgentReply`, then `ChatComposer`.
- Controls native can't back (model, mic, attach, rename, move, version switch) get `null`.

**Tests** (in `feature/chat` desktopTest, new file `ChatContentTest.kt`):
- `longReplyKeepsReplyBarReachable`: a 200-paragraph reply; `performScrollToNode` reaches the ReplyBar.
- `failedSendRetriesOnce`: a pending message with failed = true; clicking Retry calls the handler once, and the list holds one copy.
- `darkPhoneComposerUsesDarkPen`: in a dark phone theme, the composer fill equals `NomiPenColors.dark.surface` (the source's role).
- `ChatForegroundTest` and `ApprovalDecisionTest` stay green.

- [ ] Write the tests, run them (expect FAIL), redraw, run the chat feature and app tests (expect PASS), re-record the app snapshots including the dark phone chat, commit `feat(chat): redraw the chat screen with the pen thread`.

### Task 8: New chat screen

**Files:**
- Create `native/shared/feature/chat/src/commonMain/kotlin/ai/nomi/feature/chat/NewChatScreen.kt` and `NewChatViewModel.kt`.
- Modify `native/shared/app/src/commonMain/kotlin/ai/nomi/app/nav/NomiNavDisplay.kt` (add a `NewChat` nav key and its entry), `NomiApp.kt` (`newChat` opens `NewChat` instead of selecting Home) and `AppModules.kt` (Koin `viewModel { NewChatViewModel(get(), get()) }`).

**Interfaces:**
- `class NewChatViewModel(sessions: SessionRepository, chats: ChatRepository) : ViewModel` with:
  - `val draft: StateFlow<String>`
  - `val busy: StateFlow<Boolean>`
  - `val error: StateFlow<String?>`
  - `fun onDraftChange(text: String)`
  - `fun start(onStarted: (sessionId: String) -> Unit)`, which runs `SessionRepository.create()` then sends the draft. It's ignored while `busy` or when the draft is blank.
- `NewChatScreen(viewModel, onStarted: (String) -> Unit, onBack: () -> Unit)` follows `routes/(app)/chat/new/+page.svelte`:
  - **Desktop:** the h1 title, then `Starters`, then `ChatComposer`.
  - **Phone:** `PhoneChatNavBar`, then a 32dp `Mascot`, the title and intro, `PhoneStarters`, then `PhoneComposer`.
  - Copy comes from `en.json`.
  - Starters are the web's static starter list when it's static. If the web loads them, they're absent.

**Tests:** `feature/chat` desktopTest `NewChatViewModelTest.kt`, with fake repositories:
- `startCreatesThenSends`
- `blankDraftDoesNothing`
- `doubleStartCreatesOnce`
- `createFailureShowsError`
- plus a screenshot test for the phone and desktop, light and dark.

- [ ] Write the tests, run them (expect FAIL), implement, run them (expect PASS), then run the full command (expect BUILD SUCCESSFUL), commit `feat(chat): add the new chat screen`.

### Task 9: Finish

- [ ] Run the full test command. Expected: BUILD SUCCESSFUL (the known flaky `SignInViewModelTest.a_cancelled_google_sign_in_says_so` may need one re-run; note it if so).
- [ ] Add the new thread sections to the gallery (`gallery/DesignSystemGallery.kt`) and record the snapshots.
- [ ] Push `feat/native-pen-screens` and open one PR to main with no attribution.
