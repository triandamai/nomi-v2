# Sora Labs Studio & Team Calibration Runbook

Operator and team runbook for running the Sora Labs daemon, the native macOS desktop app, the Three-Tier Judgment Hierarchy, the 13-Module Forensic Extractor, the Dual-Engine Verifier, and promoting vetted craft lessons into Sora v5 memory.

For the underlying isolated benchmark and Keep-or-Revert mutation loop, see [Sora Local Testing & Evolution Lab](./local-evolution-lab.md) and the [`sora-train`](../../.claude/skills/sora-train/SKILL.md) skill.

---

## 1. Starting the Sora Labs Daemon

`eval/sora-lab/server.mjs` serves the Studio API (`/api/*`), live Server-Sent Events (`/api/events`), media assets (`/api/media/*`), and the web UI (`/`).

- **Local solo mode (loopback `127.0.0.1`):**
  ```bash
  node eval/sora-lab/server.mjs --port 4310
  ```
- **LAN team mode (binds `0.0.0.0` with PIN auth):**
  ```bash
  node eval/sora-lab/server.mjs --port 4310 --lan --pin <PIN>
  ```
  When `--pin` is set, every `/api/*` request except `GET /api/health` requires `Authorization: Bearer <PIN>` or `x-sora-pin: <PIN>`.
- **Optional daemon flags:**
  - `--host <addr>` — override bind address (default `127.0.0.1`, or `0.0.0.0` with `--lan`).
  - `--captures-dir <dir1,dir2>` — expose extra screenshot directories in the swipe deck and `/api/generations`.
  - `--repo-root <dir>` — override repository root resolution.

State lives locally under `.sora-lab/`:
- `.sora-lab/votes/<expert_id>.votes.jsonl` — immutable per-expert vote logs.
- `.sora-lab/runs/<gen>/<scenario>/` — isolated generation artifacts and renders.
- `.sora-lab/references/<slug>/` — extracted reference packs and `references-index.json`.
- `.sora-lab/verifications/<id>.json` — saved Dual-Engine Verifier reports.

---

## 2. Building and Launching `Sora Labs.app` (macOS)

Build the native SwiftUI macOS application (`LSMinimumSystemVersion` 14.0):

```bash
bash scripts/build-sora-labs-mac.sh          # release build (default)
# or: bash scripts/build-sora-labs-mac.sh --debug
open "tools/sora-labs-mac/.build/Sora Labs.app"
```

The bundle outputs to `tools/sora-labs-mac/.build/Sora Labs.app` (`com.nomi.sora-labs`) and connects to `http://127.0.0.1:4310` or any LAN daemon configured in the **Server** settings sheet (including the team LAN PIN).

| Shortcut | Workspace | Purpose |
|---|---|---|
| `1` | **Swipe Arena** | Keyboard/gesture Tinder single-swipe and pairwise A/B voting with reason tags |
| `2` | **Leaderboard** | Glicko-2 rankings, Rejection-Tag Coach digest, and Tier-1 vs Tier-2 Disagreement Spotlight |
| `3` | **Moodboard** | Browse extracted taste cards, palettes, typography swaps, and reference screenshots |
| `4` | **Extractor** | Trigger single-URL 13-module extraction (`POST /api/extract`) |
| `5` | **Verifier** | Run `clone` or `inspired_layout` checks (`POST /api/verify`) and copy `fix_patch_prompt` |
| `6` | **Evolution** | Inspect generations, candidate deltas, and local capture directories |

---

## 3. Three-Tier Judgment Hierarchy

Candidate generations and reference aesthetics pass through three ordered evaluation tiers:

| Tier | Mechanism | Engine & Outputs |
|---|---|---|
| **Tier 1: Team Experts** | Human swipe + structured rejection tags | `eval/sora-lab/expert-votes.mjs` (`POST /api/votes`, `GET /api/leaderboard`) -> Glicko-2 ratings (`mu`, `phi`, `sigma`, 95% CI, tiers `strong` / `good` / `related` / `discovery`), **Rejection-Tag Coach**, and **Disagreement Spotlight** |
| **Tier 2: Blinded LLM Judge** | Randomized, label-stripped A/B evaluation | `node eval/sora-lab/cli.mjs blind-pack` + `eval/sora-lab/gate.mjs` (`unblindVotes`) -> 5-Axis Visual Taste Rubric (`/25`), Train uplift (`>= +0.5` or win rate `>= 0.65`), Holdout non-regression (`>= -0.2`) |
| **Tier 3: Deterministic Rust + Budget Gates** | Zero-cost static & byte-ceiling checks | `sora-lab adherence`, `cargo test` (`sora_benchmark_gate`), `.pen` AST & Zero-Weed checks, and `node eval/sora-lab/cli.mjs budget` (`<= 800,000` B library total, `<= 16,000` B max file, `<= 2,500` B `design.md` core, `tokenRatio <= 1.10`) |

### Tier 1 Details (`eval/sora-lab/expert-votes.mjs`)

- **Voting modes (`POST /api/votes`):**
  - `single_swipe` (`approve`, `reject`, `super_like` with 1.5x weight) on `sora_gen` or `reference` subjects.
  - `pairwise` (`left`, `right`, `tie`) comparing two candidates head-to-head.
- **Rejection-Tag Coach (`buildRejectionCoachDigest`):** Aggregates `reason_tags` from rejections and pairwise losses (`typography_scale`, `spacing_rhythm`, `color_slop`, `contrast`, `layout_overflow`, `slop_copy`, `hierarchy`, `mobile_fit`) into ranked remediation hints.
- **Disagreement Spotlight (`buildDisagreementSpotlight`):** Flags scenarios where majority Tier-1 human expert preference diverges from the Tier-2 LLM judge winner (`expert_winner !== llm_winner`) so human craft taste overrides blind LLM bias.
- **Promotion Gate Integration (`evaluatePromotion`):** When `expertSummary` is supplied to `eval/sora-lab/gate.mjs`, promotion requires both minimum quorum (`totalVotes >= 3` by default) and `candidate.mu >= baseline.mu`.

---

## 4. 13-Module Forensic Extractor & 100-Seed Corpus

The extractor turns live URLs into sanitized, open-font brand systems and Markdown taste cards without leaking third-party brand names or proprietary font licenses.

### Pipeline Scripts

1. **Playwright DOM + Viewport Crawler (`scripts/taste_extract_crawl.mjs`):**
   ```bash
   node scripts/taste_extract_crawl.mjs --url https://example.com --out .sora-lab/references/example-slug [--allow-local] [--timeout-ms 25000]
   ```
   Captures `crawl/hero.png` (`1440x900`), `crawl/full.jpg`, `crawl/mobile.png` (`390x844`), interactive button probes, and `raw-dom.json`, while detecting bot/anti-bot challenge pages (`blocked_challenge`).

2. **13-Module Synthesizer (`scripts/taste_extract_synth.mjs`):**
   ```bash
   node scripts/taste_extract_synth.mjs --raw .sora-lab/references/example-slug/raw-dom.json --out .sora-lab/references/example-slug --slug example-slug [--archetype light-editorial] [--vertical "AI & Agents"] [--llm-url <url>]
   ```
   Synthesizes the 13 canonical modules (`overview`, `brand_identity`, `colours`, `typography`, `surfaces`, `layout`, `elevation`, `interactions`, `structure`, `motion_design`, `navigation`, `icons`, `page_sections`), maps proprietary fonts to open Google Fonts (`Inter`, `Plus Jakarta Sans`, `DM Sans`, `Space Grotesk`, `Newsreader`, `JetBrains Mono`, `IBM Plex Mono`), strips third-party brand strings and banned weeds, and writes `brand-system.json` + `taste-card.md`.

3. **100-Seed Batch Runner & Indexer (`scripts/taste_batch_extract.mjs`):**
   `eval/sora-lab/reference-seeds-100.json` defines `100` primary seeds (including `5` `calibrate5` calibration seeds) plus `30` reserve seeds for automatic fallback when a primary target is blocked or fails.
   ```bash
   # Fast 5-seed calibration pass (offline synthesis)
   node scripts/taste_batch_extract.mjs --calibrate-5 --offline-synth --resume

   # Full 100-seed extraction with reserve fallback and OKLab index rebuild
   node scripts/taste_batch_extract.mjs --concurrency 4 --resume [--llm-url <url>]
   ```
   Writes `.sora-lab/references/<slug>/`, `batch-report.json`, and rebuilds the 12-dimensional OKLab palette descriptor index via `scripts/taste_index.mjs`.

---

## 5. Dual-Engine Verifier & `nomi-sora-lab` MCP Tools

### Dual-Engine Verifier (`scripts/taste_verify.mjs`)

Compare any candidate (`.pen` file/directory, `brand-system.json`, or live URL) against a reference specification across 5 weighted dimensions (`colours`, `typography`, `layout`, `surfaces`, `elevation`) plus `component_geometry`:

```bash
node scripts/taste_verify.mjs \
  --reference .sora-lab/references/ivory-serif-research/brand-system.json \
  --candidate .sora-lab/runs/gen-1/APP-01 \
  --mode inspired_layout \
  --out .sora-lab/verifications/app01-check.json
```

- **`--mode clone`:** Strict 1:1 parity across palette (`CIEDE2000` `deltaE2000`), font families, spacing/layout, surfaces, and elevation.
- **`--mode inspired_layout`:** Enforces structural rhythm, surfaces, and elevation while allowing intentional brand palette and font overrides via `brandPaletteWhitelist` and `brandFontWhitelist`.
- **Outputs:** `overall_aligned_pct`, per-dimension `aligned_pct` and token diffs, categorized `visual_identity` findings (`Palette`, `Typography`, `Components`, `Imagery`), and an actionable `fix_patch_prompt` (optionally refined via `--llm-url <url>`; pass `--allow-local` for `localhost` targets).

### `nomi-sora-lab` MCP Tools

Register the Rust MCP server via `node eval/sora-lab/cli.mjs mcp-config` (`agy mcp add nomi-sora-lab -- <repo>/backend/target/debug/sora-lab mcp`). In addition to `sora_get_prompt`, `sora_read_skill`, `sora_browse_reference`, `sora_validate_directions`, `sora_render_pen`, `sora_patch_pen`, `sora_check_adherence`, and `sora_validate_media`, `backend/crates/nomi-sora-lab/src/mcp.rs` exposes:

- **`sora_drawing_briefs`:** Returns the exact instructions the live product gives the model that draws each direction, with the taste card each one is drawn from. Same code as staging and production (`directions_engine::drawing_briefs`).
- **`sora_look_at_design`:** Returns the picture of a drawn artboard with the exact instructions the live product looks at it with, and the problems it measured (contrast, collisions, half-empty screens, stretched cards).
- **`sora_search_references`:** Searches the Taste Library references index (`query`, optional `index_path`, `tier`, `vertical`, `limit`) and optionally writes a **4x3 PNG contact sheet** when `contact_sheet_out` is provided.
- **`sora_verify_design`:** Runs 5-axis verification (`reference_json`, plus `candidate_pen` or `candidate_json`, and `mode`: `clone` or `inspired_layout`) and returns alignment scores plus `fix_patch_prompt`.

---

## 6. Promoting Vetted Team Expert Lessons to Sora v5 `design_memory_lessons`

Once Tier-1 team votes, Rejection-Tag Coach digests, and Mode 1 evolution confirm a durable, cross-scenario craft rule:

1. **Record the sanitized `global_craft` lesson:**
   ```bash
   cargo run --manifest-path backend/Cargo.toml --bin sora-lab -- lessons record \
     --store eval/sora-lab/curated-global-lessons.json \
     --vertical fnb \
     --modality design \
     --kind visual_qa_fix \
     --generation gen-2 \
     --summary "Use tabular numerals and >= 4.5:1 text contrast on pricing cards."
   ```
   `backend/crates/nomi-sora-lab/src/lessons.rs` enforces allowed modalities (`design`, `deck`, `video`, `asset`), lesson kinds (`self_fix`, `direction_win`, `feedback_resolved`, `visual_qa_fix`), `MAX_SUMMARY_CHARS`, URL/`@`/currency/brand-token rejection, and normalized deduplication.

2. **Generate deterministic SQL seeds for `design_memory_lessons`:**
   ```bash
   cargo run --manifest-path backend/Cargo.toml --bin sora-lab -- lessons sql \
     --store eval/sora-lab/curated-global-lessons.json \
     --out .sora-lab/curated-global-lessons.sql
   ```
   Emits `INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary) VALUES ('global_craft', NULL, ...);` statements ready for Sora v5 `design_memory.rs` seed ingestion.

3. **Verify gates & budgets:**
   ```bash
   cargo test --manifest-path backend/Cargo.toml -p nomi-agent-design --test sora_benchmark_gate
   node eval/sora-lab/cli.mjs budget
   ```
