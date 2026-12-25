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

# 4. Prompt to first version: six prompts, one with a menu photo, with times, stops, cost and a picture of each page
npm run stack:up
EVAL_LLM_API_KEY=... npm run journey:live -- --provider openai --model gpt-5 --save results/journey.json
# After a change, fail when a moment is 20% slower or a page doesn't open:
EVAL_LLM_API_KEY=... npm run journey:live -- --provider openai --model gpt-5 --baseline results/journey.json --fail-on-regression
npm run stack:down

# 5. Unit tests
npm test
npm run test:all
```

## Sora Local Testing & Evolution Lab

### Mode 1: Direct Sora Lab (`sora-lab`)
Run fast offline structural checks and local prompt evolution loops for Sora via `sora-lab/cli.mjs`:

```bash
cd eval
npm run sora-lab -- --help
```

### Mode 2: Antigravity CLI OpenAI Bridge (`agy-llm.mjs`)
Run the real `nomi-orchestrator` against your local Antigravity CLI (`agy`) subscription through an OpenAI-compatible HTTP bridge (`http://127.0.0.1:4010` by default):

```bash
cd eval

# 1. Verify Antigravity CLI authentication before starting
node agy-llm.mjs --check-auth   # or: npm run agy-llm:check

# 2. Start the OpenAI-compatible bridge (routes intent/memory to fastModel and tool turns to mainModel)
npm run agy-llm

# 3. Point nomi-orchestrator / eval CLI at the local bridge
EVAL_MOCK_LLM_URL=http://host.docker.internal:4010 npm run smoke:mock
# Or in live mode:
EVAL_LLM_BASE_URL=http://host.docker.internal:4010/v1 EVAL_LLM_API_KEY=agy-local npm run smoke:live
```

Environment overrides for `agy-llm.mjs`:
- `AGY_BIN` (default `/Users/marioprasetyo/.local/bin/agy`)
- `AGY_LLM_PORT` (default `4010`)
- `AGY_TIMEOUT_MS` (default `180000`)
- `AGY_FAST_MODEL` / `AGY_MAIN_MODEL` / `AGY_FAST_EFFORT` / `AGY_MAIN_EFFORT`

## The journey run
`journey:live` needs `frontend-new` installed (it uses its Playwright). Without a sandbox configured in Admin only plain HTML projects can be opened, so for the other stacks point `--api-url` at a backend that has one. The times come from Admin, so the run makes its own account an admin in the stack's database; for another backend set `EVAL_PSQL` to a command that opens that database. Nothing is published, so the first link stays empty.

`examples:live` builds the four examples Home shows, from the same sentences, and saves a picture of each one that works in `frontend-new/src/lib/home/pictures/`. An example without a picture there simply fills the message box.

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

## Before a release
A release goes out only when `journey:gate` passes on it: every page of the six apps opens, and no moment is more than 20% slower than in `baselines/journey.json`. Without that file it stops before anything is built. Make it once, from a version that works well, on a backend with sandboxes:

```bash
EVAL_LLM_API_KEY=... npm run journey:live -- --api-url https://... --provider openai --model gpt-5 --save baselines/journey.json
EVAL_LLM_API_KEY=... npm run journey:gate -- --api-url https://... --provider openai --model gpt-5
```

Before a group of people is let in, rehearse with twice as many: `npm run load -- --agents 100` for a group of 50.

## The load test
`npm run load` starts one web server and three crew servers, lets everyone ask for an app within 8 seconds, kills one crew server after 20 seconds, and lets the AI provider refuse every call for 20 seconds halfway. The model is a stand-in that writes at the speed of a real one, so a run costs nothing. It passes when every build finishes, every agent worked at the same time and pages open in under a second.

```bash
(cd ../backend && cargo build -p nomi-app)
createdb nomi_load
LOAD_DATABASE_URL=postgres://nomi:nomi@localhost:5432/nomi_load npm run load -- --agents 75
```

Use a new, empty database for every run. A broker has to listen on `MQTT_BROKER_HOST` and `MQTT_BROKER_PORT`, and `EVAL_PSQL` opens the database when `psql` isn't installed here.
