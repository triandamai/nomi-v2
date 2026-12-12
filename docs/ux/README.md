# Nomi UX & Design Engineering

> **Archived (Code-First Transition):** The legacy 3-agent `Nomi.pen` pipeline (`ux-lead` → `pen-designer` → `ui-engineer`, `/ship`, and `.claude/hooks/require-ux-contract.sh`) has been retired. **Code is now the single source of truth.**

## Active Workflow

- **User stories (start here):** [INDEX.md](INDEX.md) — one story per file in [flows/](flows/); add one with `node scripts/new-user-story.mjs`.
- **Designer & Design Engineer Playbook:** [docs/design-engineering-guide.md](../design-engineering-guide.md)
- **Design System Component Index:** [frontend-new/src/lib/ui/INDEX.md](../../frontend-new/src/lib/ui/INDEX.md)
- **Live Design System Portal:** `http://localhost:5175/ds`
- **Live Redesigned App Preview:** `http://localhost:5175/redesign`
- **Design System Architecture Reference:** [docs/design-system-v4-wiki.md](../design-system-v4-wiki.md)
- **Bundled Agent Skills (20 skills, zero setup):** `.agents/skills/` and `.claude/skills/`

## Active Guards

- `frontend-new/src/lib/ui/lint/uxFlowLint.test.ts` — user stories: INDEX ↔ flows sync, every user-facing page covered, real routes and `src/lib/ui` paths, and the detail each status needs.
- `.claude/hooks/design-guard.sh` — non-blocking `PostToolUse` guardrail for `$lib/ui/`, `/ds`, and `/redesign` edits (`INDEX.md` sync, presentational boundaries, OKLCH tokens, motion & input safety).
- `frontend-new/src/lib/ui/lint/uiSystemLint.test.ts` — deterministic CI lint enforcing `INDEX.md` two-way sync, strict one-way layer imports, presentational boundaries, closed union props, zero raw hex, zero `transition: all`, WCAG 2.2 input rules, and zero code comments.
- `.githooks/commit-msg` + `.claude/settings.json` + `.github/workflows/no-ai-attribution.yml` — strict zero AI attribution across commits, trailers, PR titles, and PR bodies.

## Legacy Reference Files

Historical proposals (`docs/ux/proposals/`) and `docs/ux/flow-registry.md` (pen frame ids, archived) remain for context; [INDEX.md](INDEX.md) replaces the registry. Do not create new `40-ux-contract.md` files or block UI edits on `Nomi.pen`.
