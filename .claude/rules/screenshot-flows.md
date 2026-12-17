# Screenshot-Captured Flows Only — Zero `.pen` in `docs/ux/flows/` (Critical)

Nomi Flows (`/flows`) documents real production UI using **Playwright-captured Dark & Light WebP screenshots** paired with lightweight `.flow.json` manifests — **never hand-drawn `.pen` files**.

## Non-Negotiable Rules
1. **No `.pen` files in `docs/ux/flows/`:** Never create, reintroduce, or commit `*.pen` files under `docs/ux/flows/`. (`uxFlowLint.test.ts` fails CI if any `.pen` file appears there. Sora's in-app Design Studio `.pen` canvas is separate and unaffected.)
2. **Code is the single source of truth:** Build or update screens directly on Design System v4 (`$lib/ui/`) first — never draw duplicate mockups by hand before building.
3. **One manifest per user story:** Every user story (`docs/ux/flows/<ID>-<slug>.md`) links `- **Flow:** \`docs/ux/flows/<ID>-<slug>.flow.json\`` (`version: 1`) containing its screen frames (`id`, `name`, `x`, `y`, `width`, `height`, `state`, `viewport`, `platform`, `liveRoute`, `caption`, `captures: { dark, light }`), sections, and connected orthogonal arrows (`edges`).
4. **Auto-capture real Dark & Light screenshots in the same PR:** After changing any user-facing UI route or adding a new flow state, rebuild and run:
   ```bash
   cd frontend-new && npm run build && npm run flows:snap
   ```
   (Use `npm run flows:snap -- --story <ID>` to refresh one story quickly.) Each capture writes both `<frame>-{dark,light}.webp` and its paired `<frame>-{dark,light}.inspect.json` DOM/token map for `/flows` Dev Mode inspection. Commit them under `docs/ux/flows/captures/<STORY_ID>/` alongside the updated `<ID>-<slug>.flow.json` in the same PR.
5. **Keep captures lean & static-gallery safe:** Store captures strictly under `docs/ux/flows/captures/` as compressed WebP (`quality: 0.80`, `1280×800` desktop / `390×844` mobile) — never under `frontend-new/static/`, so `build-gallery` stays strictly within its 511-file limit via `virtual:nomi-flow-captures`.
6. **Verify visually in `/flows`:** Open `/flows?story=<ID>` in Dark and Light modes at Desktop (`1280×800`) and Mobile (`390×844`) and confirm real screenshots render cleanly with accurate flow arrows and zero broken images.
