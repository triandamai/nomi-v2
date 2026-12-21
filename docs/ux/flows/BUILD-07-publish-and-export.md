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
1. Press Publish; review the unpublished changes.
2. Confirm; the app is live on its address.
3. Or open Deployments and roll back to v2.
4. Or export the full repo.

## States
| State | Behaviour |
|---|---|
| **Empty** | Never-published app shows its reserved `warungkopi.apps.nomi.build` address, version `v1` summary, and primary **Publish** + **Export code** actions. |
| **Loading** | Publish dialog and deploy status strip stream real build/dispatch progress (`Cloudflare Workers for Platforms` or `Shipyard`) while `.zip` / GitHub export shows active packaging progress. |
| **Error** | Plain-language recovery banner when a publish fails (with **Ask Koda to fix**), custom DNS verification is still propagating, or GitHub token needs reconnecting (`SET-04`). |
| **Populated** | Version list with Roll back; domain and team panels. |
| **Mobile** | Publish in the mobile bar; tools sheet for Deployments and Domain. |

## Viewports
- Desktop 1280×800: Publish in the preview bar.
- Tablet 820×1180: same.
- Mobile 390×844 and 320 reflow: Publish in the mobile bar, dialogs as sheets.

## Components
- `src/lib/ui/blocks/OpsPanel.svelte`
- `src/lib/ui/blocks/MilestoneCard.svelte`
- `src/lib/ui/primitives/Dialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/build` publish and export dialogs.
- New in `$lib/ui`: none.
- Route-local: none.

## Notes from the preview
- The preview's publish dialog says "1 verified update" even with 0 changes.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
