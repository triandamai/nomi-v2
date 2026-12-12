# AUTH-06 — Set up my workspace on first run

- **Status:** `designed`
- **Domain:** AUTH
- **Routes:** `/(auth)/first-run`
- **Backend:** `account.rs`, `orgs.rs`, `crew_settings.rs`
- **Preview:** `/redesign?view=onboarding`
- **PR:** none yet
- **E2E:** none yet

## User story
As a brand-new user, I want a three-step setup (workspace, goal, crew), so that Nomi fits my work from the first prompt.

## Acceptance
- Three steps with a visible step count; back keeps what I typed.
- The workspace name I choose appears in the workspace switcher afterwards.
- The goal I pick changes the starter prompts on Home.
- Skipping is possible and lands on Home with sensible defaults.

## Happy path
1. Name the workspace (default "Warung Kopi Bu Siti").
2. Pick what to build first: run a business, ship web apps, or decks and brand.
3. Meet the crew (6 tiles).
4. "Enter workspace" lands on Home.

## States
| State | Behaviour |
|---|---|
| **Empty** | Step 1 with the suggested name selected. |
| **Loading** | Not designed yet: saving the workspace. |
| **Error** | "Name your workspace" when step 1 is blank. Not designed yet: save failure. |
| **Populated** | Goal and crew tiles with real crew names. |
| **Mobile** | Crew grid drops to 2 columns under 380px. Not designed yet: mobile tab bar must be hidden during first run. |

## Viewports
- Desktop 1280×800: centred card.
- Tablet 820×1180: centred card.
- Mobile 390×844 and 320 reflow: full-width card, 2-column crew grid.

## Components
- `src/lib/ui/blocks/OnboardingFlow.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/RadioGroup.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/auth` first-run steps.
- New in `$lib/ui`: none.
- Route-local: none.

## Notes from the preview
- In the preview the new workspace name is not added to the switcher and the goal is ignored; production must do both.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
