# SET-02 — Choose models or bring my own key

- **Status:** `designed`
- **Domain:** SET
- **Routes:** `/(app)/settings/models`
- **Backend:** `llm_models.rs`, `model_options.rs`, `provider_connections.rs`
- **Preview:** `/settings/models`
- **Flow:** `docs/ux/flows/SET-02-models-and-keys.flow.json`
- **PR:** #681 (backend #680)
- **E2E:** `e2e/backend/settings-models.e2e.ts`, `e2e/backend/settings-crew.e2e.ts`

## User story
As a builder, I want to pick my default models or use my own API key, so that I control quality and cost.

## Acceptance
- New chats and Koda each have a default model.
- Each provider says who pays and how many of its models are in the picker.
- A key is checked before it’s kept, and never shown again.
- Any OpenAI-compatible address can be connected.

## Happy path
1. Open Models & keys and pick what new chats start with.
2. Connect a provider: search, paste the key, Check and connect.
3. Tick the models to show in the picker.
4. Open a provider to switch models on or off, or disconnect it.

## States
| State | Behaviour |
|---|---|
| **Empty** | Only the models included with Nomi. |
| **Loading** | The check button is busy while the key is tried. |
| **Error** | The key’s field says why it was refused; nothing is kept. |
| **Populated** | Nomi’s models plus a connected provider. |
| **Mobile** | Rows, then a provider on its own screen. |

## Viewports
- Desktop 1280×800: a large popup over the page the person was on, sections on the left.
- Tablet 820×1180: the same popup, narrower.
- Mobile 390×844 and 320 reflow: each section is its own screen with a way back.

## Components
- `src/routes/(app)/SettingsPopup.svelte`
- `src/lib/ui/blocks/SettingsScreen.svelte`
- `src/lib/ui/blocks/SettingsGroup.svelte`
- `src/lib/ui/blocks/SettingRow.svelte`
- `src/lib/ui/primitives/Select.svelte`
- `src/lib/ui/primitives/Switch.svelte`
- `src/lib/ui/blocks/ConfirmDialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: none.
- Route-local: `settings/models/ConnectProvider.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
