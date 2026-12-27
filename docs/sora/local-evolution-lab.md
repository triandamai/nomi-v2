# Sora Local Testing & Evolution Lab

Runbook for evaluating and evolving Sora (`nomi-agent-design`) locally in strict isolation before merging prompt, skill, diagnostic, or memory changes.

For step-by-step operator commands inside Antigravity, see the [`sora-train`](../../.claude/skills/sora-train/SKILL.md) skill.

---

## 1. Sora's 4 Evolvable Genes

Changes to Sora's design quality map onto four distinct surfaces ("genes"), each bounded by tests and token/byte budgets:

| Gene | Repository Surface | How Sora Uses It |
|---|---|---|
| **1. Skills and formats** | `backend/crates/nomi-agent-design/library/` and `backend/crates/nomi-agent-design/formats/` | Sora has no design skills at the moment. A new one is a folder `library/<area>/<skill>/SKILL.md`, read on demand via `read_design_skill` (`library.rs`). How a canvas, a slide deck and a video file work is in `formats/` and always in front of her (`formats.rs`). |
| **2. Stage Prompts** | `backend/crates/nomi-soul/seed/agents/design*.md` (`design.md`, `design-media-rules.md`, `design-preview-rules.md`, `design-change-rules.md`, `design-handoff-rules.md`) and `backend/crates/nomi-agent-core/src/prompts.rs` | Core system prompt plus progressive stage rules injected via `stage_rules(...)` in `nomi-agent-design/src/lib.rs` as a chat advances from directions to preview, feedback, and Koda handoff. |
| **3. Global Craft RAG** | `backend/crates/nomi-agent-core/src/design_memory.rs` and `eval/sora-lab/curated-global-lessons.json` | Retrieves `craft_lessons` and `taste_lessons` (vector search with vertical fallback) and injects concise global craft guidance into Sora's context. |
| **4. Deterministic Gates** | `backend/crates/nomi-agent-design/src/adherence.rs`, `render.rs`, `tools.rs`, `tests/sora_benchmark_gate.rs`, and `eval/suites/sora-benchmark.mjs` | Zero-cost checks run on every artifact: `audit_taste_diagnostics`, layout/contrast adherence, valid `.pen` JSON AST, `data-composition-id` video root, Zero-Weed Floor (`gsap` / `npx hyperframes` / `<template` bans), and anti-slop checks. |

---

## 2. Mode 1 vs Mode 2

| Dimension | Mode 1: Fast Evolution Loop | Mode 2: Full-Stack E2E Nomi Eval |
|---|---|---|
| **Engine** | `sora-lab` binary (`backend/Cargo.toml`) + `nomi-sora-lab` MCP + Antigravity swarm | `nomi-orchestrator` + `nomi-turn` + `nomi-agent-design` + `eval/agy-llm.mjs` + ephemeral Postgres (`nomi_sora_lab`) + EMQX |
| **Artifacts & State** | `.sora-lab/runs/<gen>/<scenario>/` and `.sora-lab/worktrees/<genId>/` | Isolated `eval/` stack + `eval/results/*.json` |
| **Grading** | Blinded judge subagent inspects PNGs via `read_file` on 5-Axis Rubric (`/25`) + `sora-lab adherence` | Deterministic `validateSoraArtifact` + optional `--judge` (`/25`) & `--replicates N` |
| **When to use** | Rapid Gen-0 baselines and iterative Train/Holdout mutation cycles on Sora's 4 genes | Final end-to-end verification of routing, tool loops, DB memory injection, token deltas, and latency (`p50Ms`/`p95Ms`) |

### Quick Commands

- **Mode 1 setup:**
  ```bash
  cargo build --manifest-path backend/Cargo.toml --bin sora-lab
  node eval/sora-lab/cli.mjs mcp-config
  ```
- **Mode 2 auth & run:**
  ```bash
  node eval/agy-llm.mjs --check-auth
  node eval/cli.mjs --suite sora-fast --mode live
  ```
  Always tear down the ephemeral `nomi_sora_lab` stack afterward (`cd eval && npm run stack:down`).

---

## 3. Benchmark Pack & Train / Holdout Split

All evaluation draws from the 18 canonical scenarios in [`docs/sora/visual-benchmark-pack.md`](./visual-benchmark-pack.md) across `design` (`APP-01`–`APP-06`), `deck` (`DECK-01`–`DECK-04`), `video` (`VID-01`–`VID-04`), and `asset` (`ASSET-01`–`ASSET-04`), with the 6 `[FAST]` scenarios (`APP-01`, `APP-02`, `DECK-01`, `DECK-02`, `VID-01`, `ASSET-01`) forming the rapid ablation subset.

To prevent prompt or library overfitting:
- **Train split:** Used by the Mutation Coach to diagnose failure clusters, `sora-lab adherence` warnings, and blinded judge critiques, and to propose 1–3 surgical 1–2 file edits inside `.sora-lab/worktrees/<genId>/`.
- **Holdout split:** Strictly withheld from the Mutation Coach during diagnosis and editing. Both baseline and candidate runs are evaluated on Holdout only after edits are committed to the candidate worktree.

---

## 4. Keep-or-Revert Promotion Contract

Every candidate generation is gated by `node eval/sora-lab/cli.mjs decide ...` and visual sign-off:

1. **CI gates green:** `nomi-agent-design` tests (including `sora_benchmark_gate`) and deterministic `eval` validators pass with zero bypassed assertions.
2. **Zero deterministic regression:** No newly introduced `.pen` AST errors, video Zero-Weed violations, placeholder slop, or adherence failures.
3. **Train uplift:** Positive median `/25` improvement on the Train split (or equivalent quality with significant warning/token reduction).
4. **Holdout non-regression (`>= -0.2`):** Holdout median `/25` delta must be `>= -0.2` relative to the baseline champion.
5. **Byte & token budget:** Candidate edits stay within the configured prompt/library byte and token budget.
6. **Before / After PNG approval:** Even when `decide` passes, review side-by-side Before and After PNGs before merging `.sora-lab/worktrees/<genId>/`.

If any gate fails, **REVERT** by discarding the candidate worktree and retaining the incumbent champion.

---

## 5. Phase 4: Curated Global Craft Lessons

When repeated runs reveal a generalizable craft failure across multiple prompts, promote the fix from a local prompt patch into Sora's Global Craft RAG (`design_memory.rs`):

1. Record the curated lesson with `sora-lab lessons record` into `eval/sora-lab/curated-global-lessons.json`.
2. Propose it with `sync push`, approve it in Portal → Sora Labs → Lessons, then `sync pull` and open a PR with the changed `approved_lessons.json` (see section 6 of `sora-labs-app.md`).
3. Re-run `sora_benchmark_gate` and a blinded Mode 1 pass to verify the lesson improves retrieved craft quality within budget.
