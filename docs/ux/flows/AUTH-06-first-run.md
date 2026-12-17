# AUTH-06 — Set up my workspace on first run

- **Status:** `designed`
- **Domain:** AUTH
- **Routes:** `/(auth)/first-run`
- **Backend:** `nomi-auth/src/onboarding.rs`, `orgs.rs`, `memory.rs`, `plan_checkout.rs`
- **Preview:** `/redesign?view=onboarding`
- **Flow:** `docs/ux/flows/AUTH-06-first-run.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a brand-new user, I want a short setup that asks who I am and what my business is, and shows my workspace taking shape as I answer, so that Nomi fits my work from the first prompt.

## Acceptance
- Steps: terms (only when owed), name, role, business, where I heard of Nomi, then a finish screen. The bar reads "Langkah 2 dari 5", or "dari 4" without the terms step.
- The name is required and has no Skip. Role, business and where I heard of Nomi each have Skip.
- The preview on the right updates as I type or pick, and outlines the part each step changes.
- Each step saves to the server; a refresh resumes at the same step, and Back keeps my answers.
- The workspace name I enter renames my workspace; with an invite the field is hidden.
- Role, business type and team size are added to an empty crew memory.
- The finish screen renders a backend-connected Accordion paywall (`GET /api/plans` + `GET /api/billing/terms`): a collapsible Current plan row, a monthly/annual billing switch when a 12-month discounted term is active, and separate selectable accordion cards for each active paid plan with vertical feature lists (`POST /api/billing/checkout` or `POST /api/plans/:id/checkout`); "Lewati, mulai buat aplikasi" goes to Home.

## Happy path
1. "Mau dipanggil siapa?": Budi Santoso.
2. "Apa peran kamu?": Pemilik usaha.
3. "Ceritakan usaha atau tim kamu": Kopi Budi, Makanan dan minuman, 6–10 orang.
4. "Kamu tahu Nomi dari mana?": Instagram.
5. "Siap, Budi!": upgrade, or "Lewati, mulai buat aplikasi" to Home.

## States
| State | Behaviour |
|---|---|
| **Empty** | The preview shows quiet bars for the name, workspace and details. |
| **Loading** | The pressed button shows its loading state; a second press is ignored. |
| **Error** | "Tulis nama kamu dulu." and "Beri nama workspace kamu." under the field; "Belum tersimpan. Coba lagi." when a save fails; the payment message when checkout can't open, staying on the finish screen. |
| **Populated** | The preview shows the workspace, greeting, starters for the business type and the profile row with the name and role. |
| **Mobile** | One column, preview hidden; the bottom bar sticks above the keyboard and safe area, with its buttons sharing the width. No tab bar. |

## Viewports
- Desktop 1280×800 and 1440×900: two inset sheets on the rail ground; a 3px continuous emerald progress bar pinned to the top edge of the left sheet with "Langkah X dari 5" top-right, a centered 460px step column and matching 460px bottom action bar (`← Kembali` optically aligned left, primary CTA flush right), and the live preview on the aura wash on the right.
- Tablet 820×1180: one column, preview hidden.
- Mobile 390×844 and 320 reflow: top bar with circular `<` back button and continuous emerald progress bar, one column, sticky bottom bar with 44px buttons sharing width.

## Components
- `src/lib/ui/shells/AuthShell.svelte`
- `src/lib/ui/blocks/AuthStep.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/blocks/WorkspacePreview.svelte`
- `src/lib/ui/primitives/ChoiceChips.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Checkbox.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: AuthShell `steps` layout, AuthStep `size`, WorkspacePreview, ChoiceChips. OnboardingFlow is removed.
- Route-local: the plan offer's text inside a Card.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
