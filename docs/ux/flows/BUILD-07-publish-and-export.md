# BUILD-07 — Publish, roll back, or take my code with me

- **Status:** `shipped`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `deploy.rs`, `custom_domains.rs`, `project_versions.rs`, `project_export.rs`, `domain.rs`, `project_hosting.rs`
- **Preview:** `/redesign?view=build&tool=deployments`
- **Flow:** `docs/ux/flows/BUILD-07-publish-and-export.flow.json`
- **PR:** `#640`
- **E2E:** `frontend-new/e2e/build-flow.e2e.ts`

## User story
As a builder, I want to publish to *.apps.nomi.build or my own domain, roll back to any version and export the full repo at any time, so that the app is live and still mine.

## Acceptance
- Publish shows the real unpublished change count, target version number, and live address before confirming.
- Roll back is one action on any earlier successful release whose source was kept.
- A failed publish takes its place in the chat and scrolls away with it; it never stays above the composer.
- A running publish says in plain words which step it is at; the server’s own step names are never shown.
- **Hosting**, right below Database, maps where the live app runs: the app with its domains, its Relay and the Relay functions, each with its region and address.
- Export ZIP and Push to GitHub are never harder to find than upgrade.

## Happy path
1. Press emerald **Publish** in `PreviewBar`; review the real unpublished change count, target version, and live address inside `PublishShareExportDialogs.svelte`.
2. Confirm; watch live progress until live on `*.apps.nomi.build` (or cancel mid-flight with **Stop publish**).
3. Open **Deployments** inline in the Workspace Stage to inspect past releases, copy the live link, or roll back in one click.
4. Open **Hosting** to see the app, its Relay and the functions as connected parts, and copy an address.
5. Open **Domain** (`DomainSeoPanel.svelte`) to rename the `*.apps.nomi.build` subdomain or connect a custom domain, or open **Export** anytime to download a full ZIP or push to GitHub.

## States
| State | Behaviour |
|---|---|
| **Empty** | Never-published apps show `StateBanner` (`empty`) in Deployments ("Not published yet — publish when you're ready to share your app on a live address.") with an emerald **Publish now** CTA. Domain notes custom domains unlock once live; **Export ZIP** and **Push to GitHub** remain available immediately. |
| **Loading** | **Publish** and **Deployments** are there from the moment the workspace opens; Publish shows it's checking until the overview arrives, which comes before the page's other details. The overview is read again once after a burst of project events, never once per event, and a failed read keeps what was shown. Active publish or rollback renders `ProgressBlock` with elapsed time (`tabular-nums`), status badge, and an explicit **Stop publish** button wired to `DELETE /projects/[id]/deploy?publishId=:publishId`. If it already finished before cancellation arrived, a calm notice refreshes live status cleanly. A publish that has to wake the app's backend or update its database first answers within 20 seconds and shows the same `ProgressBlock` with elapsed time and "Getting its data and backend ready first"; it goes on by itself, also when the app is closed, and has nothing to stop yet. On Google Cloud the steps are listed below it (Getting ready or Preparing database, Connecting secrets, Building your app, Packing it for the server, Preparing database for an app with its own, Starting the new version, Checking that it opens) and move on live. Hosting shows `Skeleton` cards in the map’s place. |
| **Error** | After three failed reads Deployments says it couldn't load and offers **Retry**, while the workspace keeps trying. Publish failure shows `StateBanner` (`error`) in plain human language — zero raw HTTP status numbers or backend error codes — reassuring that the previous live version stays up and offering **Ask Koda to fix** + **Try again**. One that fails after its answer was sent is listed as a failed release with its reason and is told in the chat as a card from Nomi, where it happened, with **View log** and **Fix it** on the newest one; newer messages come below it, and only the queue and what needs an answer stay at the end of the chat; an error page from the network in between is never shown. Unverified custom domains show pending DNS records (`Waiting` vs `Found`, never color-only) with copy controls and **Check now**. |
| **Populated** | `OpsPanel` (`deployments`) lists releases newest first with a `Live` badge on the active deploy, real unpublished change count ("Up to date" when `0`), 1-click **Roll back**, live URL copy/open, custom domain DNS verification + SEO settings, and prominent **Export ZIP** / **Push to GitHub** actions. Hosting draws the connected parts on a dotted canvas as cards inside zones labelled with their region (the app with its Domains card below it, Relay, Relay functions), side by side from 800px of panel width and top to bottom below that; an app without a Relay is shown alone, every working address sits on one line, cut short with an ellipsis when it’s long, and opens in a new tab; an address Nomi doesn’t know is left out, and an unknown region says so. |
| **Mobile** | Emerald **Publish** button (`>=44px`) stays visible in the 2-row mobile `PreviewBar`; Deployments, Domain, and Export open from the Tools bottom sheet inside `Dialog` sheets with `@container (max-width: 440px)` adaptive footers, `>=16px` domain/repo inputs, and zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: emerald **Publish** and **Export** in `PreviewBar`; Publish/Share/Export open as centered `Dialog` modals; Deployments and Domain open inline inside the Workspace Stage of `AppShell.svelte`.
- Tablet `820×1180`: collapsed overlay sidebar drawer with inline `~450px` Workspace Stage and viewport-capped dialogs.
- Mobile `390×844` and `320px` reflow: **Publish** in the 2-row `PreviewBar`, tools in bottom `Dialog` sheets, `>=44px` touch targets, `>=16px` inputs, zero horizontal overflow.

## Components
- `src/lib/ui/shells/AppShell.svelte`
- `src/lib/ui/blocks/OpsPanel.svelte`
- `src/lib/ui/blocks/MilestoneCard.svelte`
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/blocks/ProgressBlock.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Textarea.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Checkbox.svelte`
- `src/lib/ui/primitives/Toast.svelte`

## Design system decisions
- Rebuilt on v4 `$lib/ui/` inside `DeploymentsPanel.svelte`, `DomainSeoPanel.svelte`, and `PublishShareExportDialogs.svelte`.
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/projects/[id]/panels/DeploymentsPanel.svelte`, `HostingPanel.svelte`, `DomainSeoPanel.svelte`, and `PublishShareExportDialogs.svelte`.

## Backend boundary
- Publish, rollback, and stop-publish use `POST /api/projects/:id/deploy/publish`, `POST /api/projects/:id/deploy/publishes/:publish_id/rollback`, and `DELETE /api/projects/:id/deploy/publishes/:publish_id` (proxied via `DELETE /projects/[id]/deploy`).
- The running step is `publishes[].step`, pushed live as `PublishStep`. Hosting uses `GET /api/projects/:id/hosting`, which never returns keys.
- Export uses `GET /api/projects/:id/export` and `POST /api/projects/:id/export/github`.
- Custom domains use `GET|POST /api/projects/:id/domains`, `POST …/check`, `PUT …/primary`, and `DELETE …/:hostname`. Multi-hostname TLS stays `pending` until routed, so the UI reflects real `https` state honestly.

## Notes from the preview
- `/redesign` shows a static placeholder change count; production reads real `unpublished_changes` from `GET /projects/[id]/deploy`.

## Verification
- [x] Desktop, tablet and mobile in dark and light in the preview
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
