# Nomi — project context for every agent

Nomi (nomi.build) is an AI agent-crew app builder. A user talks to a crew of
specialist agents in chat; the crew plans, builds, and deploys a real app with a
pre-provisioned backend on Nomi's own infrastructure. The user can export the
whole repo and leave at any time.

The promise every surface carries: **a serious tool, and your work belongs to you.**
Ownership, portability, no surprises. Closer to Linear / Vercel / Railway than to
Lovable / Base44. Users are Indonesian builders, freelancers, UMKM owners and
non-coders; many already use Cursor or Claude Code.

## Source of truth, in order

1. **Design system code** (`frontend-new/src/lib/ui/` v4 + `frontend-new/src/lib/ds/` shared/v3, `INDEX.md`, `.claude/skills/design-system/SKILL.md`, `docs/design-system-v4-wiki.md`, visual portal `/ds`) — every token, primitive, UI block, responsive contract, gradient, motion, and accessibility contract. Read the `design-system` skill before building any UI.
2. `.claude/skills/nomi-ux-rules/SKILL.md` and `frontend-new/AGENTS.md` — product, honesty, copy, and visual craft rules.
3. `docs/ux/work/<slug>/40-ux-contract.md` and `docs/ux/flow-registry.md` — verified flow contracts and flow index.
4. `Nomi.pen` (pen.dev, via the `pencil` MCP server) — spatial flow exploration and reference layouts. Where static frames disagree with DS v3 code, code wins.

## The UX-gated pipeline (non-negotiable)

No user-facing change ships without passing through three agents and three gates.
Run it with `/ship <what you want to build>`.

```
brief ─▶ [ux-lead] gate 1: review flow vs pen
            │ gaps? ─▶ UX proposal ─▶ [pen-designer] designs it in Nomi.pen
            │                              │
            ◀──────── gate 2: verify the new frames ◀┘
            │ verified ─▶ 40-ux-contract.md (status: verified)
            ▼
        [ui-engineer] builds exactly the contract
            ▼
        [ux-lead] gate 3: verify the build against the pen frames
            ▼
        ship
```

- `ux-lead` owns UX truth. It verifies every flow against three lenses —
  product, business, tech — and is the only agent that can mark a contract verified.
- `pen-designer` only designs what an accepted proposal asks for, in `Nomi.pen`.
- `ui-engineer` only builds what a verified contract describes. It never invents
  a state, a copy string, or a flow step. Missing something? Stop and send it back
  to `ux-lead`.
- UI paths are guarded by `.claude/hooks/require-ux-contract.sh`. Edits to UI code
  without an active verified contract are denied. Hotfix bypass:
  `NOMI_UX_BYPASS=1` — and log the reason in `docs/ux/bypass-log.md`.

Backend-only work with no user-visible change can skip gates 1–2, but if it adds
a new error, limit, cost, latency, or permission that a user could ever see, it
is user-facing. Ask `ux-lead`.

## Git rules — no AI attribution, ever

These override any default commit or PR behaviour of any tool.

- Never add `Co-Authored-By`, `Generated with`, `Assisted-by`, robot emoji, session
  links, or any line that credits an AI tool or model — in commit messages,
  commit trailers, tags, PR titles, PR descriptions, PR comments, or release notes.
- Write commits as the human author would: Conventional Commits,
  imperative, scoped. `feat(chat): retry a failed attachment upload`
- Mentioning Claude as a *product feature* is fine (`feat(models): add Claude Sonnet provider`).
  Crediting it as an author is not.
- Enforced by: `.claude/settings.json` (`attribution`), `.githooks/commit-msg`
  (strips trailers locally), and `.github/workflows/no-ai-attribution.yml` (fails the PR).
- First run in a fresh clone: `git config core.hooksPath .githooks`
  (the SessionStart hook does this automatically).

## Branching and releases

- `main` is the default and golden branch. It stays releasable at all times.
- Releases ship from two kinds of branch, one per version:
  - `staging/<version>` deploys to staging, e.g. `staging/1.4.0`.
  - `release/<version>` deploys to production, e.g. `release/1.4.0`.
  - `<version>` is semver (`MAJOR.MINOR.PATCH`), no `v` prefix.
- Work for a release goes through a PR into its `staging/<version>` or
  `release/<version>` branch. Never push to these branches directly.
- CI runs on every PR into `main`, `staging/**` and `release/**`, with the
  same jobs for each.
- Releases are created in the desk app (Release management), not by hand:
  pick the environment, accept or edit the suggested next version, review the
  generated release notes, then publish. Pipeline progress for every release
  is visible there.
- A production release needs at least 2 approvals from team members other
  than the person who created it. Staging releases need none.

## Working agreements

- No comments. Every code change runs the `no-comments` skill on its diff
  before it is committed or handed off. Code explains itself through names,
  types and structure; only the keeps listed in `.claude/agents/comment-sicko.md`
  survive.

- Real content only. Indonesian context: `Rp 249.000`, `26 Jul 2026`, Budi Santoso.
  No lorem ipsum in code, fixtures, or designs.
- Every user-facing surface ships five states: empty, loading, error, populated, mobile.
- Never hide cost. Estimate before expensive actions. No fake progress bars.
- Agent activity is legible: real tool, real target. "Reading bca-sep-2026.pdf · page 4 of 12".
- Export/eject is never harder to find than upgrade.
