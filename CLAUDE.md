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

1. `Nomi.pen` (pen.dev, via the `pencil` MCP server) — every screen, state and flow.
2. `docs/ux/flow-registry.md` — which flows exist, their pen frame ids, and status.
3. `docs/ux/work/<slug>/40-ux-contract.md` — the verified contract for the work in progress.
4. This file and `.claude/skills/nomi-ux-rules/SKILL.md` — product and design rules.

If code and the pen file disagree, the pen file wins, unless a UX verdict in
`docs/ux/work/` says otherwise.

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
- Each release version has two branches, cut in desk (Branches):
  - `staging/<version>`, cut from `main` by default, e.g. `staging/1.4.0`.
  - `release/<version>`, cut from `staging/<version>` by default, e.g. `release/1.4.0`.
  - `<version>` is semver (`MAJOR.MINOR.PATCH`), no `v` prefix.
  - Cutting a branch deploys nothing.
- Every PR targets the newest `staging/<version>` branch, not `main` and **never another feature branch**. A new
  staging branch is cut for each release candidate, so look it up every time
  instead of reusing one you remember: `.github/scripts/pr-base.sh` prints it.
  - **Prefer a single PR:** Whenever possible, keep related work in **one single PR** directly into `staging/<version>` rather than splitting into stacked feature-branch PRs.
  - Start work from it: `git fetch origin` then
    `git switch -c <your-branch> "origin/$(.github/scripts/pr-base.sh)"`.
  - Open the PR into it: `gh pr create --base "$(.github/scripts/pr-base.sh)"`.
  - When asked to push, commit, push the branch, **and** immediately open (or update) the PR in one flow.
  - Target a `release/<version>` branch or `main` only when the user names it.
  - Never push to `staging/**` or `release/**` directly.
- CI runs on PRs and pushes to `main`, `staging/**` and `release/**`, with the
  same jobs for each. **Every failing/red CI check on a PR must be fixed:**
  inspect the failing logs, fix the root cause, push, and watch CI until all
  checks pass.
- Deploys come from tags created in desk (Releases), not by hand:
  - Nomi (backend, frontend, frontend-new): a `staging/*` branch gets
    `vX.Y.Z-stagingN` and deploys staging (`staging.yml`); a `release/*` branch
    gets `vX.Y.Z` (or `vX.Y.Z.patchN` / `vX.Y.Z.hotfixN` when choosing Patch or
    Hotfix after a production release already exists) and deploys production
    (`release.yml`). Initial production releases automatically cut the next
    `staging/X.Y.(Z+1)` release candidate branch from that commit (e.g. `0.1.37`
    creates `staging/0.1.38`).
  - Desk: tags `desk-vX.Y.Z-stagingN` (staging) or `desk-vX.Y.Z` /
    `desk-vX.Y.Z.patchN` / `desk-vX.Y.Z.hotfixN` (production, choosing Patch or
    Hotfix when that version already has a production release) and deploys
    independently via `desk-release.yml`.
  - Native app: tags `native-vX.Y.Z-stagingN[-debug]` (staging) or
    `native-vX.Y.Z[-debug]` (production) and runs `native-release.yml`.
  Pick the app, branch type and branch, review the generated release notes, then
  publish. Pipeline progress for every release is visible there.
- A production release needs at least 2 approvals from team members other
  than the person who created it, on the exact commit. Moving the release to a
  newer commit clears its approvals. Staging releases need none.
- When anyone but the founder created a production release, one of the two
  approvals comes from the founder or the CTO and the other from a co-founder
  (desk reads them from `DESK_FOUNDER_EMAIL` and `DESK_CTO_EMAIL`).
- The founder or the CTO can publish any production release without
  approvals.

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
