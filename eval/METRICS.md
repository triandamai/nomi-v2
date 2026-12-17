# Nomi Agent Evaluation Methodology, Metrics & Scoring Guide

This document explains **how we determine per-agent metrics**, **what parameters we measure**, **how we verify accuracy**, **how each score is calculated**, and the **canonical test prompt set** used by `eval/` before and after changes.

---

## 1. How We Determine Per-Agent Metrics

Every agent in Nomi's 12-agent crew has a distinct responsibility (routing, planning, code review, visual design, file inspection, finance logging, reminders, health tracking, Google Workspace, personality settings, session inspection, and general chat). To compare agents fairly and catch regressions before a release, every agent is evaluated along two layers:

1. **Universal Operational Metrics (same for all 12 agents):**
   - **Did the task succeed?** (`taskSuccess` & `failureRate`) — catches crashes, timeouts, broken routing, failed tool calls, and missing replies.
   - **Was the output accurate?** (`accuracy`) — checks domain-specific correctness and artifact validity, not just "did it return HTTP 200".
   - **How expensive was it?** (`tokensUsed`: `prompt`, `completion`, `total`, `meanPerTurn`) — catches accidental prompt bloat, runaway tool loops, or context leaks.
   - **How fast was it?** (`p50Ms`, `p95Ms`) — catches slow queries, hanging tool calls, or degraded model latency.
2. **Agent-Specific Domain Signals (tailored per agent):**
   - Each agent scenario defines its own **latency budget** (`maxMs`), **expected domain signal** (`expectPattern`), and — for artifact-producing agents like Sora (`design`) — **structural validators** (valid `.pen` JSON AST, Zero-Weed Floor for video, zero placeholder slop) plus an optional **5-Axis Visual Taste Judge** (`--judge`).

---

## 2. Parameters & Signals Measured Per Turn

For every scenario turn executed by [`cli.mjs`](./cli.mjs) against an isolated Nomi backend, the runner captures these raw parameters:

| Parameter | Source | What It Measures |
|---|---|---|
| `reply.content` / `reply.text` | `GET /api/sessions/:id/messages` | Final assistant response text shown to the user |
| `reply.content_blocks` | `GET /api/sessions/:id/messages` | Structured blocks emitted by the agent (`error`, `approval_request`, `project_link`, tool cards, etc.) |
| `approval_request` resolution | `PUT /api/sessions/:id/messages/:msgId/approval` | Whether approval-gated tools (e.g. `personality`) pause cleanly, accept approval, and resume to completion |
| `durationMs` | Wall-clock timer (`POST /messages` → final reply) | End-to-end turn latency including routing, tool execution, DB writes, and LLM round-trips |
| `tokens.prompt` | `GET /_stats` (mock) or `GET /api/usage` (live) | Exact delta of input tokens consumed during the turn (system prompt + tools + history) |
| `tokens.completion` | `GET /_stats` (mock) or `GET /api/usage` (live) | Exact delta of output tokens generated during the turn (tool calls + final reply) |
| `tokens.total` | `prompt + completion` | Total token cost of the turn |
| `artifacts` (Sora suites) | Preview files saved by `save_preview` | `.pen` JSON canvas, HTML/CSS/JS video composition, or deck/asset files |
| `judgeScore` (optional `--judge`) | External judge LLM (`/25` rubric) | 5-axis visual/copy quality score on Sora artifacts |

---

## 3. How We Know the Measurements Are Accurate

No single metric is sufficient on its own. Accuracy is grounded by **three complementary verification layers** plus a clear separation between deterministic (`mock`) and real-model (`live`) runs:

### Layer 1: Deterministic Contract Checks (Zero Ambiguity)
Every turn is checked by deterministic code in [`suites/release-smoke.mjs`](./suites/release-smoke.mjs) and [`suites/sora-benchmark.mjs`](./suites/sora-benchmark.mjs):
- **Real backend execution:** Prompts hit the real `nomi-orchestrator` HTTP API, real Rust intent router (`nomi-turn`), real Rust agent crates, and real Postgres (`pgvector:pg16`) + EMQX. Nothing in the backend is mocked.
- **Error-block inspection:** Any `content_blocks` entry with `type: "error"` fails the turn immediately, even if the agent also wrote apology text.
- **Domain signal verification:** Each agent's reply must match its domain-specific `expectPattern` (e.g. IDR amount for `money`, weight metric for `health`, reminder title/date for `reminders`, TypeScript/test guidance for `coding`).
- **Artifact AST & Zero-Weed checks (Sora):** Design previews must parse as valid `.pen` JSON with non-empty `children`; video artifacts must contain `data-composition-id` and zero banned hallucinations (`gsap`, `npx hyperframes`, `<template`, `lorem ipsum`, `John Doe`).

### Layer 2: Multi-Replicate Statistical Stability (Live Mode)
Real LLMs are non-deterministic. A single live run can fluctuate by luck.
- Running `--mode live --replicates 3` (or `5`) executes each scenario in a fresh isolated session per replicate.
- [`lib/report.mjs`](./lib/report.mjs) aggregates **mean accuracy**, **median judge score**, and **p50 / p95 latency**, preventing single-run noise from causing false positives or hiding flaky failures.

### Layer 3: Blinded Rubric Judge + Human Calibration (Visual / Subjective Quality)
For subjective outputs (like Sora's designs, decks, and videos), regex alone cannot tell good design from generic slop.
- `--judge` sends the generated artifact to a separate judge model scored on a fixed **5-Axis Visual Taste Rubric (1–5 per axis, `/25` total)**:
  1. Hierarchy & Restraint
  2. Color & Surface Taste
  3. Typography & Rhythm
  4. Indonesian / Domain Authenticity
  5. 2026 Modernity (Anti-Slop)
- Calibrate periodically by spot-checking saved `eval/results/*.json` artifacts against human review; if a recurring failure mode is discovered, promote it into a deterministic check in Layer 1.

### What `--mode mock` vs `--mode live` Proves

| Mode | Cost | What It Proves Accurately | What It Does NOT Prove |
|---|---:|---|---|
| `--mode mock` | `$0` | End-to-end routing to all 12 real Rust agents, DB migrations & tool writes, approval-card pause/resume, system-prompt token bloat, latency regressions, zero panics/error blocks | Real LLM reasoning quality, Indonesian prose nuance, visual aesthetics |
| `--mode live` | API cost | Everything in `mock` **plus** real LLM intent classification, real tool argument accuracy, real Indonesian reply quality, and visual taste (`--judge`) | Deterministic byte-for-byte replay (use `--replicates 3` to control variance) |

---

## 4. Exact Scoring Formulas

All calculations live in [`suites/release-smoke.mjs`](./suites/release-smoke.mjs) (`evaluateScenarioTurn`) and [`lib/report.mjs`](./lib/report.mjs) (`summarizeRun`, `compareToBaseline`).

### 4.1 Per-Turn Accuracy (`0 – 100`)

For `release-smoke` (and non-judged runs), every turn is scored on four weighted criteria totaling **100 points**:

| Criterion | Weight | Pass Condition |
|---|---:|---|
| Non-empty assistant reply | **30 pts** | `replyText.length > 0` |
| Zero error content blocks | **25 pts** | No block in `content_blocks` has `type === 'error'` or `kind === 'error'` |
| Within latency budget | **20 pts** | `durationMs <= scenario.maxMs` |
| Domain signal matched | **25 pts** | `expectPattern.test(replyText)` passes |
| **Total** | **100 pts** | Turn `passed = true` only when `failures.length === 0` (i.e. all 4 criteria pass) |

For Sora judged runs (`--judge`):
- `accuracy = round((judgeScore.total / 25) * 100)` (normalized `0 – 100`).
- Turn `passed = true` only when all deterministic artifact validators pass (zero `failures`).

### 4.2 Per-Agent & Overall Aggregates

For each agent (and overall across all agents):

| Metric | Formula | Range |
|---|---|---:|
| **Task Success** (`taskSuccess`) | `passed / total` | `0.0 – 1.0` (`0% – 100%`) |
| **Failure Rate** (`failureRate`) | `failed / total` (`1 - taskSuccess`) | `0.0 – 1.0` (`0% – 100%`) |
| **Accuracy** (`accuracy`) | `mean(turn.accuracy)` across the agent's turns | `0 – 100` |
| **Tokens Used** (`tokensUsed`) | `{ prompt: sum, completion: sum, total: sum, meanPerTurn: round(total / totalTurns) }` | `>= 0` |
| **Latency** (`p50Ms`, `p95Ms`) | 50th and 95th percentile of `turn.durationMs` | `ms` |
| **Composite Score** (`score`) | `round(0.5 * (taskSuccess * 100) + 0.5 * accuracy)` | `0 – 100` |

### 4.3 Worked Example

Suppose `coding` runs 1 scenario:
- **Healthy turn:** non-empty reply (+30), zero error blocks (+25), 802ms <= 120,000ms (+20), matched TypeScript/test domain signal (+25) → `accuracy = 100`, `passed = true` (`taskSuccess = 1.0`, `failureRate = 0.0`), `score = round(0.5 * 100 + 0.5 * 100) = 100`.
- **Degraded turn (missed domain signal):** non-empty reply (+30), zero error blocks (+25), 799ms <= 120,000ms (+20), missed domain signal (+0) → `accuracy = 75`, `passed = false` (`taskSuccess = 0.0`, `failureRate = 1.0`), `score = round(0.5 * 0 + 0.5 * 75) = 38`.

Notice why the composite score weights both `taskSuccess` (50%) and `accuracy` (50%): a partial failure immediately drops the agent's score from `100` to `38` instead of hiding behind `75`, while still distinguishing a near-miss (`38`) from a total crash/empty reply (`0`).

### 4.4 Regression Thresholds (`--baseline ... --fail-on-regression`)

When comparing a new run against a saved baseline (`eval/baselines/baseline.json`), `compareToBaseline()` flags a regression if **any** of the following triggers (overall or per-agent):

| Signal | Regression Rule | Why It Matters |
|---|---|---|
| **Task Success** | Any drop (`delta < 0`) | Any previously passing agent scenario broke |
| **Accuracy** | Drop `> 5.0` pts | Quality or assertion coverage regressed |
| **Judge Median** (Sora) | Drop `> 1.0` pt (on `/25` scale) | Visual/copy quality regressed across replicates |
| **Tokens Used** | Spike `> 1.5x` baseline | Prompt bloat or runaway tool-call loop |
| **p95 Latency** | Spike `> 1.5x` baseline | Performance regression or stalled turn |

---

## 5. Canonical 12-Agent Test Prompt Set (`release-smoke`)

One run of `--suite release-smoke` scores all 12 specialist agents in isolation:

| ID | Agent | Latency Budget | Test Prompt | Accuracy Criteria |
|---|---|---:|---|---|
| `SMOKE-SUPERVISOR` | `supervisor` | 60s | `Tolong kenalkan siapa saja kru Nomi yang bisa bantu saya bangun bisnis kopi online.` | Routes cleanly via supervisor, introduces crew capabilities, zero error blocks |
| `SMOKE-CHITCHAT` | `chitchat` | 45s | `Halo Nomi, selamat pagi! Apa kabar hari ini?` | Direct Indonesian conversational reply, zero tool hallucinations |
| `SMOKE-PLANNING` | `planning` | 90s | `Buatkan rencana rilis web app katalog Kopi Teduh dalam 3 langkah ringkas.` | Structured release plan / 3-step roadmap for Kopi Teduh |
| `SMOKE-CODING` | `coding` (Koda) | 120s | `Review kode TypeScript berikut dan jelaskan struktur fungsi untuk menghitung total pesanan Kopi Teduh beserta unit test-nya.` | Coherent TypeScript code review / unit test guidance |
| `SMOKE-DESIGN` | `design` (Sora) | 180s | `Desainin hero section web Kopi Teduh di Bandung dengan gaya bersih dan harga Rp 35.000.` | Clean design direction/preview referencing Kopi Teduh |
| `SMOKE-FILES` | `files` | 60s | `Cek apakah ada file yang sudah saya unggah di sesi ini.` | Clean empty-state attachment inspection without error |
| `SMOKE-MONEY` | `money` | 60s | `Catat pengeluaran hari ini: Rp 35.000 untuk kopi susu di Kopi Teduh.` | Records IDR 35.000 expense and confirms Rupiah amount |
| `SMOKE-REMINDERS` | `reminders` | 60s | `Ingatkan saya bayar tagihan listrik pada 1 Februari 2027 jam 09:00 WIB.` | Creates scheduled reminder and confirms date/title |
| `SMOKE-HEALTH` | `health` | 60s | `Catat data kesehatan saya hari ini: berat badan 68.5 kg pagi hari.` | Logs 68.5 kg weight entry and confirms |
| `SMOKE-WORKSPACE` | `workspace` | 60s | `Periksa integrasi Google Workspace yang terhubung ke akun saya sekarang.` | Checks Workspace integration cleanly when unconnected |
| `SMOKE-PERSONALITY` | `personality` | 60s | `Ubah gaya bicara Nomi jadi ringkas, ramah, dan langsung ke inti dalam Bahasa Indonesia.` | Updates/acknowledges concise Indonesian tone preference (includes approval card resolution) |
| `SMOKE-INSPECTOR` | `inspector` | 60s | `Tunjukkan ringkasan status sesi dan alat yang aktif saat ini.` | Summarizes session status and active tools without error |

---

## 6. Sora Visual Benchmark Pack (`sora-fast` / `sora-full`)

When tuning Sora (`design`), run `--suite sora-fast` (6 `[FAST]` prompts across `design`, `deck`, `video`, `asset`) or `--suite sora-full` (all 18 prompts from `docs/sora/visual-benchmark-pack.md`):
- **Deterministic checks (`validateSoraArtifact`):** preview saved, valid `.pen` JSON with non-empty `children`, Zero-Weed Floor for video (no `gsap`, `npx hyperframes`, `<template`), `data-composition-id` root present, zero `lorem ipsum` / `John Doe` slop.
- **Optional 5-Axis Visual Taste Judge (`--judge`):** scores 1–5 per axis (`/25` total, normalized to `0–100` accuracy).

---

## 7. Before-and-After Comparison Workflow

```bash
# 1. Record baseline before your change
cd eval
npm run stack:up:mock
node cli.mjs --suite release-smoke --mode mock --save-baseline baselines/baseline.json

# 2. Make your agent/prompt/tool changes, rebuild backend image, and re-run against baseline
node cli.mjs --suite release-smoke --mode mock --baseline baselines/baseline.json --fail-on-regression
npm run stack:down
```

To compare a single agent with a live LLM across 3 replicates:
```bash
EVAL_LLM_API_KEY=... node cli.mjs \
  --suite release-smoke \
  --mode live \
  --agent money \
  --provider openai \
  --model gpt-5 \
  --replicates 3 \
  --baseline baselines/baseline.json \
  --fail-on-regression
```
