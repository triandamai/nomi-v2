# SET-05 — Understand my plan, credits and payments

- **Status:** `designed`
- **Domain:** SET
- **Routes:** `/(app)/settings/plan`
- **Backend:** `me_plan.rs`, `plans.rs`, `plan_checkout.rs`, `billing.rs`, `usage.rs`
- **Preview:** `/settings/plan`
- **Flow:** `docs/ux/flows/SET-05-plan-and-billing.flow.json`
- **PR:** #681 (backend #680)
- **E2E:** `e2e/backend/settings-plan.e2e.ts`

## User story
As an Indonesian builder, I want to see what I use and pay in Rupiah with no surprises, so that I never get an unexpected bill.

## Acceptance
- Usage shows the share of the month’s allowance that is used, by crew member and by model, and when it resets.
- Every plan admin has switched on shows as a card with its price, limits and models, for 1, 6 or 12 months.
- The exact total in Rupiah, coupon included, is shown before paying.
- Automatic renewal can be switched off at any time.
- A payment that’s waiting can be continued or cancelled, and past ones are listed.

## Happy path
1. Open Plan & usage and see what’s left this month.
2. See which crew member used the most.
3. Compare the plan cards, pick one and a length, add a coupon, and read the total.
4. Pay, and come back to the new plan.

## States
| State | Behaviour |
|---|---|
| **Empty** | Free plan, nothing used yet. |
| **Loading** | Rows shaped like the section; the total is worked out as choices change. |
| **Error** | A refused coupon or payment says why and keeps the choices. |
| **Populated** | Pro at Rp 249.000 a month, partly used. |
| **Mobile** | The same rows on their own screen. |

## Viewports
- Desktop 1280×800: a large popup over the page the person was on, sections on the left.
- Tablet 820×1180: the same popup, narrower.
- Mobile 390×844 and 320 reflow: each section is its own screen with a way back.

## Components
- `src/routes/(app)/SettingsPopup.svelte`
- `src/lib/ui/blocks/SettingsScreen.svelte`
- `src/lib/ui/blocks/SettingsGroup.svelte`
- `src/lib/ui/blocks/SettingRow.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Switch.svelte`
- `src/lib/ui/primitives/Input.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: none.
- Route-local: `settings/plan/PlanOffers.svelte`, `settings/plan/PlanDialog.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
