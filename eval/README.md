# Nomi Isolated Release Eval & Agent Benchmark (`eval/`)

Self-contained directory for running the real `nomi-orchestrator` binary inside an isolated ephemeral Docker Compose stack (`postgres/pgvector` + `emqx` + optional deterministic `mock-llm`). Does **not** block PR, staging, or release CI — triggered on demand from **Desk** (via GitHub Actions `workflow_dispatch`) or locally.

## Quick Start (Local)

```bash
cd eval

# 1. Deterministic 12-agent smoke run ($0 cost)
npm run stack:up:mock
npm run smoke:mock
npm run stack:down

# 2. Live LLM 12-agent verification
npm run stack:up
EVAL_LLM_API_KEY=... npm run smoke:live -- --provider openai --model gpt-5
npm run stack:down

# 3. Live Sora tuning benchmark (6-prompt fast pack x 3 replicates + 5-axis rubric judge)
npm run stack:up
EVAL_LLM_API_KEY=... npm run bench:sora -- --provider openai --model gpt-5 --save-baseline results/sora-baseline.json
# After tuning Sora, diff against baseline:
EVAL_LLM_API_KEY=... npm run bench:sora -- --provider openai --model gpt-5 --baseline results/sora-baseline.json --fail-on-regression
npm run stack:down

# 4. Unit tests
npm test
```

## Triggering from Desk / GitHub Actions
Dispatch `.github/workflows/release-eval.yml` (`workflow_dispatch`) with:
- `suite`: `release-smoke` (all 12 agents) | `sora-fast` (6 prompts) | `sora-full` (18 prompts)
- `mode`: `mock` | `live`
- `agent`: optional filter (e.g. `design`, `coding`, `money`)
- `backend_image`: optional pre-built release/staging image tag
- `provider`, `model`, `replicates`, `judge`: live benchmarking parameters

## Documentation & Baselines
- [METRICS.md](./METRICS.md) — How per-agent metrics are determined, parameters measured per turn, 3-layer accuracy verification, exact scoring formulas, regression thresholds, and the 12-agent canonical prompt set.
- [baselines/baseline.md](./baselines/baseline.md) & [baselines/baseline.json](./baselines/baseline.json) — Recorded 12-agent baseline scores used for before/after `--baseline` comparison.

