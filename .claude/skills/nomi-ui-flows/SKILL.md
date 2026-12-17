---
name: nomi-ui-flows
description: Rules and schema for maintaining repo-synced screenshot-captured .flow.json maps and Dark/Light WebP captures in Nomi Flows (/flows). Use whenever creating or updating any user story or UI screen in Nomi.
---

# Nomi UI Flows (Screenshot-Captured `.flow.json` per User Story)

Every user story in Nomi pairs its markdown spec with a lightweight `.flow.json` manifest and real auto-captured Dark & Light WebP screenshots of the live `$lib/ui/` routes so the whole team inspects the exact shipped UI in `/flows` — with **zero** hand-drawn `.pen` files under `docs/ux/flows/`.

## Mandatory workflow rule

- **Build in code first (`$lib/ui/`):** Code is the single source of truth. Never draw `.pen` mockups under `docs/ux/flows/`.
- **Pair every story with `.flow.json`:** Whenever you pick up or create a user story (`docs/ux/flows/<ID>-<slug>.md`), your PR **must** create or update its paired **`docs/ux/flows/<ID>-<slug>.flow.json`** and link it in the story header: `- **Flow:** \`docs/ux/flows/<ID>-<slug>.flow.json\``.
- **Scaffold new stories:** `node scripts/new-user-story.mjs <DOMAIN> <slug> "<title>" --route <route>` automatically generates both `<ID>-<slug>.md` and starter `<ID>-<slug>.flow.json`, and updates `docs/ux/INDEX.md`.
- **Auto-capture real screenshots:** After building or modifying a user-facing UI route, run:
  ```bash
  cd frontend-new && npm run build && npm run flows:snap
  ```
  (Or `npm run flows:snap -- --story <ID>` for one story.) This launches Playwright Chromium against the built `frontend-new` app, captures real Dark & Light WebP screenshots (`1280×800` desktop + `390×844` mobile) plus `.inspect.json` DOM/token metadata into `docs/ux/flows/captures/<STORY_ID>/`, and updates `<ID>-<slug>.flow.json`.

## `.flow.json` schema (`version: 1`)

```json
{
  "version": 1,
  "storyId": "AUTH-03",
  "route": "/(auth)/sign-in",
  "capturedAt": "2026-12-17T02:00:00.000Z",
  "sections": [
    { "id": "auth-03-main", "title": "AUTH-03 — Sign in", "frameIds": ["auth-03-entry", "auth-03-mobile"] }
  ],
  "frames": [
    {
      "id": "auth-03-entry",
      "name": "1 · Sign in (Email / Google)",
      "x": 0,
      "y": 0,
      "width": 1280,
      "height": 800,
      "state": "populated",
      "viewport": "desktop",
      "platform": "web",
      "liveRoute": "/sign-in",
      "caption": "Primary sign-in entry with Google OAuth and email code.",
      "captures": {
        "dark": "docs/ux/flows/captures/AUTH-03/signin-desktop-dark.webp",
        "light": "docs/ux/flows/captures/AUTH-03/signin-desktop-light.webp"
      }
    }
  ],
  "edges": [
    {
      "id": "auth-03-e1",
      "fromFrameId": "auth-03-entry",
      "toFrameId": "auth-03-mobile",
      "fromSide": "bottom",
      "toSide": "top",
      "label": "Mobile viewport",
      "kind": "branch"
    }
  ]
}
```

## Capture storage & static gallery budget

- Store all screenshots strictly under `docs/ux/flows/captures/<STORY_ID>/<frame>-{dark,light}.webp` (never under `frontend-new/static/`).
- `frontend-new/vite-plugins/nomi-flows.ts` lazy-loads per-story captures via `virtual:nomi-flow-captures/<ID>` as WebP data URIs so production loads fast and `build-gallery` stays strictly within its 511-file limit.
- Uncaptured `proposed` stories render clean spec placeholder cards in `/flows` until built and snapped.

## Editing & verifying in `/flows`

1. Open `http://localhost:5175/flows` (or the staging/production `nomi-gallery` Cloudflare deployment).
2. Toggle **Dark / Light** in the top bar to verify instant screenshot swapping on every captured screen.
3. Toggle **Edit flow** to reposition frames, add frames, or drag between frame ports to wire orthogonal flow arrows, then click **Save flow** (writes directly to `docs/ux/flows/<ID>-<slug>.flow.json` locally, or opens a PR targeting staging on hosted Cloudflare Workers).
4. Use **Sync / Live** on any frame with `liveRoute` to overlay the live running SvelteKit route inside the frame.

## Mechanical validation

Run before every push:

```bash
cd frontend-new && npx vitest run --project unit src/lib/ui/lint/uxFlowLint.test.ts src/lib/flows/flows.test.ts
```

`uxFlowLint.test.ts` fails CI if any `.pen` file exists under `docs/ux/flows/`, if a `.flow.json` fails schema validation or has dangling arrow/section references, if any capture path referenced in `.flow.json` is missing on disk, or if a story's `- **Flow:**` link is broken.
