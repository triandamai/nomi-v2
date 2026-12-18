# BUILD-07 — Publish, roll back, or take my code with me

- **Status:** `designed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `deploy.rs`, `custom_domains.rs`, `project_versions.rs`, `project_export.rs`, `domain.rs`
- **Preview:** `/redesign?view=build&tool=deployments`
- **Flow:** `docs/ux/flows/BUILD-07-publish-and-export.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want to publish to *.apps.nomi.build or my own domain, roll back to any version and export the full repo at any time, so that the app is live and still mine.

## Acceptance
- Publish shows what changes, the version number and the cost (if any) before confirming.
- Roll back is one action on any earlier version.
- Export is never harder to find than upgrade.

## Happy path
1. Press emerald **Publish** in `PreviewBar`; review the real unpublished change count, target version, and live address before confirming.
2. Confirm; watch live progress until the app is live on `*.apps.nomi.build` (or cancel mid-flight with **Stop publish**).
3. Open **Deployments** to inspect past releases, copy the live link, or roll back to any earlier successful version in one click.
4. Open **Domain** to rename the `*.apps.nomi.build` subdomain or connect a custom domain, or open **Export** anytime to download a full ZIP or push directly to GitHub.

## States
| State | Behaviour |
|---|---|
| **Empty** | An app that has never been published shows `StateBanner` (`empty`) in Deployments ("Not published yet — publish when you're ready to share your app on a live address.") with an emerald **Publish now** CTA. Domain settings note that custom domains unlock once the app is live; **Export ZIP** and **Push to GitHub** remain available immediately. |
| **Loading** | While a publish or rollback is running, the Publish dialog and Deployments row show calm live progress (`ProgressBlock`) with elapsed time (`tabular-nums`), status badge, and an explicit **Stop publish** button wired to `DELETE /projects/[id]/deploy?publishId=:publishId`. If the publish already completed before cancellation arrived, a calm notice ("This publish already finished.") refreshes the live status cleanly. |
| **Error** | Publish failure (build error, oversized bundle, backend setup error, or network drop) shows `StateBanner` (`error`) in plain human language — zero raw HTTP status numbers or backend error codes — reassuring that the previous live version stays up and offering **Ask Koda to fix** + **Try again**. Unverified custom domains list each pending DNS record (`Waiting` vs `Found`, never color-only) with copy controls and **Check now**, keeping **Make primary** disabled with plain guidance until every record is verified. |
| **Populated** | `OpsPanel` (`deployments`) lists releases newest first with a `Live` badge on the active deploy, real unpublished change count ("Up to date" when `0`), 1-click **Roll back** on every earlier successful release whose source was kept, live URL copy/open, custom domain DNS verification panel, and prominent **Export ZIP** / **Push to GitHub** actions. |
| **Mobile** | Emerald **Publish** button (`>=44px`) stays visible in the mobile `PreviewBar`; Deployments, Domain, and Export open inside `Dialog` bottom sheets with `@container (max-width: 440px)` adaptive footers (1-button full-width, 2-button 50/50, 3+ buttons stacked above primary), `>=16px` domain/repo inputs, and zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: emerald **Publish** and **Export** in `PreviewBar`; Publish confirmation opens as a centered `Dialog`; Deployments and Domain open inside the workspace tool panel.
- Tablet `820×1180`: same structure with `320px` chat rail and responsive dialog widths capped inside the viewport.
- Mobile `390×844` and `320px` reflow: **Publish** in mobile `PreviewBar`, tools in bottom `Dialog` sheets, `>=44px` touch targets, `>=16px` inputs, zero horizontal overflow.

## Components
- `src/lib/ui/blocks/OpsPanel.svelte`
- `src/lib/ui/blocks/MilestoneCard.svelte`
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/blocks/ProgressBlock.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Toast.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/build` publish, rollback, domain, and export dialogs rebuilt on `$lib/ui/`.
- New in `$lib/ui`: none.
- Route-local: publish polling loop, DNS record check actions, and GitHub push form.

## Backend boundary
- Publish, rollback, and stop-publish use `POST /api/projects/:id/deploy/publish`, `POST /api/projects/:id/deploy/publishes/:publish_id/rollback`, and `DELETE /api/projects/:id/deploy/publishes/:publish_id` (proxied via `DELETE /projects/[id]/deploy`).
- Export uses `GET /api/projects/:id/export` (metadata + archive download) and `POST /api/projects/:id/export/github`.
- Custom domains use `GET|POST /api/projects/:id/domains`, `POST …/check`, `PUT …/primary`, and `DELETE …/:hostname`. Multi-hostname TLS stays `pending` until Shipyard routes additional hostnames, so the UI reflects the real `https` state honestly.

## Notes from the preview
- The `/redesign` preview's publish dialog shows a static "1 verified update" placeholder; production reads real `unpublished_changes` from `GET /projects/[id]/deploy`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
