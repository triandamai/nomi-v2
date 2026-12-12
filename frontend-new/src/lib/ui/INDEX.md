# Nomi Design System v4 — Component Index

Read this index before creating or choosing any UI component. Every file in `primitives/`, `blocks/`, and `shells/` is two-way synced by `src/lib/ui/lint/uiSystemLint.test.ts`.

## Primitives (`src/lib/ui/primitives/`)

- Button: primary, secondary, ghost, or danger action control. Use iconOnly with ariaLabel for icon buttons. `src/lib/ui/primitives/Button.svelte`
- Input: single-line text, email, search, or password field with label and inline error (`>= 16px` mobile). Use Textarea for multi-line text and OtpInput for codes. `src/lib/ui/primitives/Input.svelte`
- Textarea: multi-line form text field with label and error. Use PromptComposer for agent prompts. `src/lib/ui/primitives/Textarea.svelte`
- Select: native dropdown for short fixed option lists (`>= 16px` mobile). Use CommandPalette once the list needs search. `src/lib/ui/primitives/Select.svelte`
- Switch: immediate on/off setting toggle (`role="switch"` with 44px mobile touch area). Use Checkbox inside forms that wait for Save. `src/lib/ui/primitives/Switch.svelte`
- Checkbox: native checkbox with shared label hit target. Use Switch for instant settings. `src/lib/ui/primitives/Checkbox.svelte`
- RadioGroup: mutually exclusive labelled options with hints. Use Segmented for compact 2–3 way mode toggles. `src/lib/ui/primitives/RadioGroup.svelte`
- Segmented: tactile recessed 2–3 way selector (`Low / Medium / High`, `System / Light / Dark`, `Chat / Preview`). Use RadioGroup when options need descriptions. `src/lib/ui/primitives/Segmented.svelte`
- Badge: compact status or count pill (`neutral`, `accent`, `warn`, `danger`, `violet`) with optional dot. Use Button for clickable actions. `src/lib/ui/primitives/Badge.svelte`
- Card: surface container (`flat`, `panel`, `floating`) with concentric corners. Use StateBanner for empty, loading, error, or offline states. `src/lib/ui/primitives/Card.svelte`
- Dialog: accessible modal on Desktop/Tablet that becomes a bottom sheet on Mobile. Use Popover for lightweight anchored menus. `src/lib/ui/primitives/Dialog.svelte`
- Popover: anchored floating menu on Desktop/Tablet that becomes a bottom sheet on Mobile. Use Dialog for confirmations or forms. `src/lib/ui/primitives/Popover.svelte`
- Toast: persistent `role="status"` live-region status stack. Use StateBanner for inline persistent errors. `src/lib/ui/primitives/Toast.svelte`
- Skeleton: calm loading placeholder (`line`, `card`, `circle`, static under reduced motion). Use StateBanner kind="loading" for full section placeholders. `src/lib/ui/primitives/Skeleton.svelte`

## UI Blocks (`src/lib/ui/blocks/`)

- AuthCard: sign-in, register, and password-reset card over Nomi Aura mist with validate-on-submit form. Use OtpInput for verification codes. `src/lib/ui/blocks/AuthCard.svelte`
- OtpInput: 4- or 6-digit numeric verification code (`type="text" inputmode="numeric"`, paste-safe). Use Input for normal text fields. `src/lib/ui/blocks/OtpInput.svelte`
- OnboardingFlow: 3-step first-run workspace setup (Workspace, Focus, Meet Your Crew). Use SettingsShell for post-onboarding changes. `src/lib/ui/blocks/OnboardingFlow.svelte`
- PromptComposer: Aura-rimmed prompt box with Attach, App/Deck/Chat mode, ModelPicker, voice, and dynamic emerald CTA (1-row Desktop, 2-row Mobile). Use Input for simple search bars. `src/lib/ui/blocks/PromptComposer.svelte`
- StarterChips: bare-mascot quick prompt chips (wrap Desktop, horizontal swipe Mobile). Use Segmented for stateful filters. `src/lib/ui/blocks/StarterChips.svelte`
- CommunityCard: real 16:9 UI screenshot card with translucent inset outline and zero gradient overlay. Use ProjectCard for the user's own apps. `src/lib/ui/blocks/CommunityCard.svelte`
- CrewRow: crew messenger thread row with bare 32px mascot (or 2×2 room cluster), role pill, Needs you/unread dot, and preview. Use InboxRow for checklist reminders. `src/lib/ui/blocks/CrewRow.svelte`
- ThinkingTimeline: borderless text-shimmer thinking trigger + aligned vertical rail with edits, reasoning, chips, and emerald Finished check (no orb). Use BuildConsole for raw terminal logs. `src/lib/ui/blocks/ThinkingTimeline.svelte`
- ModelPicker: Nomi Credits vs BYOK model picker + Low/Medium/High reasoning segmented tray (popover Desktop, bottom sheet Mobile). Use Select for non-model choices. `src/lib/ui/blocks/ModelPicker.svelte`
- MessageArtifactCard: inline `Preview / Code / Copy / Expand` live component block or project launch card inside chat. Use PreviewBar inside the full Build Workspace. `src/lib/ui/blocks/MessageArtifactCard.svelte`
- ChatTurn: user bubble or crew reply turn with bare mascot, elapsed time, feedback bar, and follow-ups. Use CrewRow in sidebar thread lists. `src/lib/ui/blocks/ChatTurn.svelte`
- PreviewBar: adaptive workspace bar (`Preview / Code / Design`, device toggle, version, Publish on Desktop; `< Back`, Tools, Publish, `Chat | Preview`, Console on Mobile). Use TopBar for non-build screens. `src/lib/ui/blocks/PreviewBar.svelte`
- MilestoneCard: version snapshot card (`v3`, title, Current badge, duration, History link). Use OpsPanel kind="deployments" for the full version list. `src/lib/ui/blocks/MilestoneCard.svelte`
- BuildConsole: collapsible runtime log drawer with live error count. Use ThinkingTimeline for agent reasoning steps. `src/lib/ui/blocks/BuildConsole.svelte`
- OpsPanel: Build Workspace operational blocks (`deployments`, `monitor`, `database` with keyboard-scrollable tables). Use Card for generic content. `src/lib/ui/blocks/OpsPanel.svelte`
- ProjectCard: user app card with bare mascot, status badge, DB/version count, Export, and Open workspace. Use CommunityCard for public showcase builds. `src/lib/ui/blocks/ProjectCard.svelte`
- SettingsShell: full 10-section settings layout (left sub-rail Desktop, horizontal pills Tablet/Mobile). Use AppShell for top-level app navigation. `src/lib/ui/blocks/SettingsShell.svelte`
- SettingRow: standardized accessible setting row pairing title/hint with a trailing control. Use InboxRow for dismissible notifications. `src/lib/ui/blocks/SettingRow.svelte`
- PlanCard: Starter plan credit meter (`Manage ↗`, 5px emerald bar, usage %, reset date). Use StateBanner kind="cost" for single-action estimates. `src/lib/ui/blocks/PlanCard.svelte`
- InboxRow: notification/reminder row with 44px-extended check target, bare mascot, and Open action. Use CrewRow for chat threads. `src/lib/ui/blocks/InboxRow.svelte`
- StateBanner: Nomi's 5 honest system states (`empty`, `loading`, `offline`, `error`, `cost`). Use Toast for transient confirmations. `src/lib/ui/blocks/StateBanner.svelte`
- WaitlistForm: public waitlist sign-up, an email field and its button on one row (stacking below 440px of container). `full` adds an optional disclosure for business type and what to build; `inline` is email only; `align` centres the note; `labelHidden` keeps the email label for screen readers only, where the button already names the action. It has closed `idle / submitting / done / closed / error / offline` states and field errors through `aria-describedby`. Presentational: the route wires `action`, `attach` (enhance) and copy. Use AuthCard for account sign-in. `src/lib/ui/blocks/WaitlistForm.svelte`

## Shells (`src/lib/ui/shells/`)

- AppShell: unified 3-tier frame (Desktop macOS inset panel + Spine + Rail, Tablet slide-over Rail drawer, Mobile full-bleed stage + bottom slot). Use SettingsShell for settings sub-navigation. `src/lib/ui/shells/AppShell.svelte`
- MobileTabBar: 5-tab safe-area bottom navigation bar (`Home`, `Crew`, `Apps`, `Inbox`, `Settings`) with `aria-current="page"` and unread badges. Hide inside detail Chat/Build views. `src/lib/ui/shells/MobileTabBar.svelte`
- TopBar: sticky 52px transparent or frosted header with optional mobile Back button and leading/trailing slots. Use PreviewBar inside Build Workspace. `src/lib/ui/shells/TopBar.svelte`
- CommandPalette: `⌘K` global search modal (centered Desktop/Tablet, bottom sheet Mobile). Use Input for inline list filtering. `src/lib/ui/shells/CommandPalette.svelte`
- PublicShell: signed-out public frame (soft aura wash, a clear bar that turns frosted once the page scrolls, Nomi mark on the leading edge, text-link page nav and a trailing slot on the trailing edge, footer slot). The layout fills the trailing slot, e.g. language and the join action. Bar and footer sit on a 680px reading column; pages set text in `--ps-column` and size wider pieces with `--ps-gutter`. Used by /waitlist, /manifesto and /beta-closed. Use AppShell for the signed-in app. `src/lib/ui/shells/PublicShell.svelte`
