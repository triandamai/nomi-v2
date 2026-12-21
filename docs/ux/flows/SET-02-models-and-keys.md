# SET-02 — Choose models or bring my own key

- **Status:** `designed`
- **Domain:** SET
- **Routes:** `/(app)/settings/models`
- **Backend:** `llm_models.rs`, `model_options.rs`, `provider_connections.rs`
- **Preview:** `/redesign?view=settings`
- **Flow:** `docs/ux/flows/SET-02-models-and-keys.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want to pick my default model and thinking level or use my own API key, so that I control quality and cost.

## Acceptance
- The model list shows which use Nomi credits and which use my key.
- A key is verified before saving and is never shown in full again.

## Happy path
1. Open Models & Keys.
2. Choose the default model.
3. Paste an OpenAI key and Verify.

## States
| State | Behaviour |
|---|---|
| **Empty** | No keys yet: only Nomi-credit models. |
| **Loading** | Verify & Save button shows busy spinner while testing the provider API key and fetching available models. |
| **Error** | Plain-language `StateBanner` when a key is rejected or the provider endpoint is unreachable, keeping the key masked and never exposing raw status codes. |
| **Populated** | Key "sk-proj-••••••••8a2f". |
| **Mobile** | One column. |

## Viewports
- Desktop 1280×800: settings section.
- Tablet 820×1180: same.
- Mobile 390×844 and 320 reflow: one column.

## Components
- `src/lib/ui/blocks/SettingsShell.svelte`
- `src/lib/ui/blocks/SettingRow.svelte`
- `src/lib/ui/blocks/ModelPicker.svelte`
- `src/lib/ui/primitives/Input.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/settings` model rows.
- New in `$lib/ui`: none.
- Route-local: none.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
