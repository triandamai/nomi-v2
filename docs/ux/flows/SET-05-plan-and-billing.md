# SET-05 — Understand my plan, credits and payments

- **Status:** `designed`
- **Domain:** SET
- **Routes:** `/(app)/settings/plan`
- **Backend:** `me_plan.rs`, `plans.rs`, `plan_checkout.rs`, `billing.rs`, `usage.rs`
- **Preview:** `/redesign?view=settings`
- **Flow:** `docs/ux/flows/SET-05-plan-and-billing.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As an Indonesian builder, I want clear credits, plans in Rp, coupons and a smooth local checkout, so that I never get a surprise bill.

## Acceptance
- Usage shows percent used, what used it, and the reset date.
- Plans show prices in Rp (Rp 249.000/bulan) with what changes when upgrading.
- Checkout supports local methods and shows a receipt.

## Happy path
1. Open Plan & Usage.
2. See "Starter plan · Rp 249.000/mo" at 62%.
3. Export usage as CSV or upgrade.

## States
| State | Behaviour |
|---|---|
| **Empty** | Free plan with zero token usage displays 0% meter, clear monthly allowance, reset date, and Rp plan comparison cards. |
| **Loading** | Skeleton usage meter and plan cards while fetching current cycle usage and billing terms. |
| **Error** | Plain-language `StateBanner` if local payment or checkout initialization fails, with preserved plan/coupon selection and Retry. |
| **Populated** | Starter plan, 62% of credits used. |
| **Mobile** | One column. |

## Viewports
- Desktop 1280×800: settings section.
- Tablet 820×1180: same.
- Mobile 390×844 and 320 reflow: one column.

## Components
- `src/lib/ui/blocks/SettingsShell.svelte`
- `src/lib/ui/blocks/PlanCard.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/settings` plan parts.
- New in `$lib/ui`: none.
- Route-local: checkout.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
