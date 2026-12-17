# Nomi Agent Evaluation & Benchmark Report

- **Suite:** `release-smoke` | **Mode:** `mock` | **Model:** `nomi-eval-mock`
- **Overall Score:** **100/100**
- **Task Success:** **12/12** (100.0%) · **Failure Rate:** 0.0%
- **Accuracy:** **100/100**
- **Tokens Used:** `103326` total (`102620` prompt + `706` completion, avg `8611`/turn)
- **Latency:** p50 `802ms` · p95 `1618ms`

## Per-Agent Scorecard

| Agent | Score | Task Success | Accuracy | Failure Rate | Tokens Used | p50 | p95 | vs Baseline |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `supervisor` | **100** | 1/1 (100%) | 100 | 0% | 5347 | 832ms | 832ms | — |
| `chitchat` | **100** | 1/1 (100%) | 100 | 0% | 5796 | 807ms | 807ms | — |
| `planning` | **100** | 1/1 (100%) | 100 | 0% | 9914 | 799ms | 799ms | — |
| `coding` | **100** | 1/1 (100%) | 100 | 0% | 9800 | 802ms | 802ms | — |
| `design` | **100** | 1/1 (100%) | 100 | 0% | 21802 | 811ms | 811ms | — |
| `files` | **100** | 1/1 (100%) | 100 | 0% | 5825 | 831ms | 831ms | — |
| `money` | **100** | 1/1 (100%) | 100 | 0% | 5834 | 820ms | 820ms | — |
| `reminders` | **100** | 1/1 (100%) | 100 | 0% | 5384 | 797ms | 797ms | — |
| `health` | **100** | 1/1 (100%) | 100 | 0% | 7590 | 789ms | 789ms | — |
| `workspace` | **100** | 1/1 (100%) | 100 | 0% | 9651 | 796ms | 796ms | — |
| `personality` | **100** | 1/1 (100%) | 100 | 0% | 10277 | 1618ms | 1618ms | — |
| `inspector` | **100** | 1/1 (100%) | 100 | 0% | 6106 | 800ms | 800ms | — |

## Scenario Results

| Scenario | Agent | Status | Accuracy | Tokens | Latency | Notes |
|---|---|---|---:|---:|---:|---|
| `SMOKE-SUPERVISOR` | `supervisor` | PASS | 100 | 5347 | 832ms | ok |
| `SMOKE-CHITCHAT` | `chitchat` | PASS | 100 | 5796 | 807ms | ok |
| `SMOKE-PLANNING` | `planning` | PASS | 100 | 9914 | 799ms | ok |
| `SMOKE-CODING` | `coding` | PASS | 100 | 9800 | 802ms | ok |
| `SMOKE-DESIGN` | `design` | PASS | 100 | 21802 | 811ms | ok |
| `SMOKE-FILES` | `files` | PASS | 100 | 5825 | 831ms | ok |
| `SMOKE-MONEY` | `money` | PASS | 100 | 5834 | 820ms | ok |
| `SMOKE-REMINDERS` | `reminders` | PASS | 100 | 5384 | 797ms | ok |
| `SMOKE-HEALTH` | `health` | PASS | 100 | 7590 | 789ms | ok |
| `SMOKE-WORKSPACE` | `workspace` | PASS | 100 | 9651 | 796ms | ok |
| `SMOKE-PERSONALITY` | `personality` | PASS | 100 | 10277 | 1618ms | ok |
| `SMOKE-INSPECTOR` | `inspector` | PASS | 100 | 6106 | 800ms | ok |
