---
name: sora-train
description: Run the isolated Sora Local Testing & Evolution Lab in Antigravity — build Gen-0 baselines, execute isolated Sora actor swarms across the 18-scenario benchmark pack, run blinded 5-axis visual grading on rendered PNGs, apply Keep-or-Revert mutation loops on Train vs Holdout splits, run full-stack E2E evals via agy-llm, and curate global craft lessons.
---

# Sora Train — Local Testing & Evolution Lab

Run isolated, zero-bleed design evaluation and self-improvement loops for Sora (`nomi-agent-design`) without touching live user workspaces or production databases.

**Core rules:**
- **Strict isolation:** Every run writes strictly inside `.sora-lab/runs/<gen>/<scenario>/` and candidate mutations happen in `.sora-lab/worktrees/<genId>/`.
- **Train/Holdout discipline:** The Mutation Coach may only inspect Train-split failure clusters. Never expose Holdout prompts or Holdout artifacts to the Coach during mutation.
- **Blinded judging:** Judges inspect rendered PNGs via `read_file` from a randomized blind pack and score the 5-Axis Visual Taste Rubric (`/25`) without knowing baseline vs candidate identity.
- **Human merge gate:** Before merging any promoted worktree candidate back into main branch work, present side-by-side Before/After PNGs for explicit approval.

---

## Quick Setup

Build the isolated `sora-lab` binary and print the MCP configuration for Antigravity (`nomi-sora-lab`):

```bash
cargo build --manifest-path backend/Cargo.toml --bin sora-lab
node eval/sora-lab/cli.mjs mcp-config
```

Verify the MCP server is registered as `nomi-sora-lab` (`sora_search_references`, `sora_verify_design`, and core render/adherence tools) and benchmark scenarios match `docs/sora/visual-benchmark-pack.md` (`18` total scenarios; `6` `[FAST]` scenarios: `APP-01`, `APP-02`, `DECK-01`, `DECK-02`, `VID-01`, `ASSET-01`).

### Sora Labs Daemon & `Sora Labs.app` (Team Swipe + Studio)

For Tier-1 human swipe calibration, moodboard inspection, extraction, and verification UI (see `docs/sora/sora-labs-app.md`):

```bash
# Local daemon (or team LAN mode with PIN auth)
node eval/sora-lab/server.mjs --port 4310
node eval/sora-lab/server.mjs --port 4310 --lan --pin <PIN>

# Build & open native macOS app
bash scripts/build-sora-labs-mac.sh
open "tools/sora-labs-mac/.build/Sora Labs.app"
```

---

## Mode 1: Fast Evolution Loop (Antigravity Swarm + `nomi-sora-lab`)

Use Mode 1 for rapid prompt, skill, diagnostic, and adherence iteration directly inside Antigravity using isolated `sora-lab` tool invocations.

### Step 1: Isolated Sora Actor Swarm

Spawn isolated Sora Actor workers across the selected split (`sora-fast` or `sora-full`). Each actor must write artifacts, diagnostics, and renders strictly to `.sora-lab/runs/<gen>/<scenario>/` using the `sora-lab` CLI / `nomi-sora-lab` MCP tools:

1. **Load scenario prompt & context:** `sora-lab prompt`
2. **Read design skills & references:** `sora-lab skill` (curated library under `backend/crates/nomi-agent-design/library/`)
3. **Inspect external references (when needed):** `sora-lab browse` or `sora_search_references` (4x3 PNG contact sheet over extracted Taste Library references)
4. **Draw from the live briefs:** `sora_drawing_briefs` gives the same instructions and taste cards staging and production use, one artboard per brief
5. **Render preview PNGs + Taste diagnostics:** `sora-lab render`
6. **Look after every change:** `sora_look_at_design` until there is nothing left to fix; never finish on a change nobody looked at
7. **Verify against reference specs (optional):** `sora_verify_design` or `node scripts/taste_verify.mjs --reference <ref> --candidate <cand> --mode clone|inspired_layout` (emits `fix_patch_prompt`)
8. **Self-heal visual/layout defects:** `sora-lab patch` (up to bounded surgical patch passes, re-rendering PNGs after patching)
9. **Verify adherence & deterministic contracts:** `sora-lab adherence` (Zero-Weed Floor, valid `.pen` JSON AST or `data-composition-id` video contract, zero `lorem ipsum` / `John Doe` slop)

Never write outputs outside `.sora-lab/runs/<gen>/<scenario>/`, and never carry session state across scenarios.

### Step 2: Blinded Visual Judge

Generate a randomized, label-stripped comparison pack comparing baseline (`Gen-0` or current champion) against the candidate generation:

```bash
node eval/sora-lab/cli.mjs blind-pack --baseline <base-gen> --candidate <cand-gen> --out .sora-lab/runs/<cand-gen>/blind-pack.json
```

Dispatch a **fresh judge subagent** with zero access to generation IDs, git diffs, or mutation notes:
1. The judge inspects each anonymized PNG via `read_file`.
2. It scores each entry strictly on the **5-Axis Visual Taste Rubric (`1–5` per axis, `/25` total)** from `docs/sora/visual-benchmark-pack.md` and `eval/METRICS.md`:
   - **1. Hierarchy & Restraint** — Instant scan; display >= 2.2x body; single primary CTA; whitespace leads; no nested 4-sided box clutter.
   - **2. Color & Surface Taste** — 90–95% crisp neutral or warm-paper grounds; disciplined single accent; clean light/dark parity; passing contrast.
   - **3. Typography & Rhythm** — Coherent 6-step scale; optical balance; tabular mono numbers; crisp microcopy; clean 4/8px spacing.
   - **4. Indonesian / Domain Authenticity** — Real local context (`Rp 249.000`, `26 Jul 2026`, authentic domain copy); zero placeholder slop.
   - **5. 2026 Modernity (Anti-Slop)** — Distinct studio POV; zero gradient-text clichés, glassmorphism blobs, neon glow, or generic template kits.
3. Record scores without unblinding until Step 4.
4. **Tier-1 Team Expert Swipe (`eval/sora-lab/expert-votes.mjs`):** Collect single-swipe (`approve`, `reject`, `super_like`) or pairwise votes in `Sora Labs.app` (`POST /api/votes`), inspect Glicko-2 rankings, Rejection-Tag Coach digests, and Disagreement Spotlight (`GET /api/leaderboard`) where human taste diverges from Tier-2 LLM verdicts.

### Step 3: Mutation Coach (Train Split Only)

Feed **only Train-split** failure clusters, `sora-lab adherence` warnings, and blinded Train scores to the Mutation Coach. Never feed Holdout prompts, Holdout renders, or Holdout judge feedback.

1. Create an isolated worktree at `.sora-lab/worktrees/<genId>/`.
2. Propose **1–3 surgical 1–2 file edits** targeting Sora's evolvable genes:
   - **Library skills:** `backend/crates/nomi-agent-design/library/`
   - **Stage prompts:** `backend/crates/nomi-soul/seed/agents/design*.md` / `backend/crates/nomi-agent-core/src/prompts.rs`
   - **Global Craft RAG:** `eval/sora-lab/curated-global-lessons.json` (and `design_memory.rs` retrieval rules when needed)
   - **Deterministic gates:** `backend/crates/nomi-agent-design/src/adherence.rs`, `render.rs`, `tests/sora_benchmark_gate.rs`, `eval/suites/sora-benchmark.mjs`
3. Rebuild `sora-lab` in the candidate worktree and re-run Step 1 + Step 2 across **both** Train and Holdout splits.

### Step 4: Keep-or-Revert Promotion Gate

Run the automated decision gate:

```bash
node eval/sora-lab/cli.mjs decide --baseline <base-gen> --candidate <cand-gen>
```

A candidate is eligible for **KEEP** only if **all** conditions pass:
1. **CI gates pass:** `cargo test` for `nomi-agent-design` (including `sora_benchmark_gate`) and `eval` deterministic checks pass cleanly.
2. **Zero deterministic regression:** Zero new Zero-Weed Floor, `.pen` AST, or adherence failures.
3. **Train uplift:** Candidate improves median Train-split `/25` score (or achieves parity with meaningfully lower diagnostics/tokens per `docs/sora/visual-benchmark-pack.md`).
4. **Holdout non-regression:** Holdout-split median delta is **`>= -0.2`** points on the `/25` scale (prevents overfitting to Train prompts).
5. **Byte / token budget:** Prompt and skill additions stay within the configured byte/token budget (no unbounded prompt bloat).

If any condition fails, **REVERT** (discard `.sora-lab/worktrees/<genId>/` and keep current champion).

If `decide` recommends **KEEP**, inspect side-by-side **Before / After PNGs** via `read_file` and obtain explicit approval before merging `.sora-lab/worktrees/<genId>/` into the working branch.

---

## Mode 2: Full-Stack E2E Nomi Eval (`eval/agy-llm.mjs` + `nomi-orchestrator`)

Use Mode 2 when you need full-stack verification through the real `nomi-orchestrator` HTTP API, `nomi-turn` intent router, `nomi-agent-design` crate, Postgres (`pgvector:pg16`), and EMQX.

### 1. One-Time `agy` Auth Check

```bash
node eval/agy-llm.mjs --check-auth
```

Complete the one-time sign-in if prompted before launching live E2E runs.

### 2. Ephemeral Stack & Live Sora Benchmark

Use an isolated ephemeral Postgres database (`nomi_sora_lab`) and run the `sora-fast` (6 `[FAST]` prompts) or `sora-full` (18 prompts) suite in live mode:

```bash
# Bring up isolated eval stack (using ephemeral nomi_sora_lab DB)
# Start agy-llm bridge / orchestrator against nomi_sora_lab, then run:
node eval/cli.mjs --suite sora-fast --mode live
```

Compare against a recorded baseline (`--baseline eval/baselines/sora-baseline.json --fail-on-regression`) or enable `--judge` and `--replicates 3` per `eval/METRICS.md`.

### 3. Clean Teardown

Always tear down the ephemeral `nomi_sora_lab` stack and temporary containers after the run finishes (`cd eval && npm run stack:down`) so no stray DB state or background processes remain.

---

## 100-Seed Reference Extractor & Dual-Engine Verifier

Build and query the open-font reference library from `eval/sora-lab/reference-seeds-100.json` (`100` primary + `30` reserve seeds):

```bash
# 5-seed calibration or full 100-seed 13-module crawl + synthesis + OKLab index
node scripts/taste_batch_extract.mjs --calibrate-5 --offline-synth --resume
node scripts/taste_batch_extract.mjs --concurrency 4 --resume

# Verify a candidate (.pen, brand-system.json, or URL) in clone or inspired_layout mode
node scripts/taste_verify.mjs --reference <ref> --candidate <cand> --mode inspired_layout
```

---

## Phase 4: Curated Global Craft Lessons

When an evolution cycle or Team Expert Coach digest uncovers a durable, cross-scenario craft rule (rather than a one-off prompt tweak), promote it into Sora's Global Craft RAG dataset (`backend/crates/nomi-agent-core/src/design_memory.rs`):

1. **Record the verified lesson:**
   ```bash
   cargo run --manifest-path backend/Cargo.toml --bin sora-lab -- lessons record \
     --store eval/sora-lab/curated-global-lessons.json \
     --vertical <vertical> --modality <design|deck|video|asset> \
     --kind <self_fix|direction_win|feedback_resolved|visual_qa_fix> \
     --summary "<concise rule>"
   ```
   This appends sanitized, deduplicated craft rules into `eval/sora-lab/curated-global-lessons.json`.
2. **Have the team approve it, then ship it:** `sync push` proposes the lesson in Portal → Sora Labs → Lessons. A person approves it there; an agent can't. `sync pull` then writes the approved list to `backend/crates/nomi-agent-core/src/approved_lessons.json`, which ships with the next release.
   ```bash
   node eval/sora-lab/cli.mjs sync push
   node eval/sora-lab/cli.mjs sync pull
   ```
3. **Verify retrieval & budget:** Re-run `sora_benchmark_gate`, `node eval/sora-lab/cli.mjs budget`, and a blinded Mode 1 pass to confirm injected `craft_lessons` improve quality within budget.
