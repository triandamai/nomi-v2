/**
 * Scorecard aggregation, per-agent metrics (taskSuccess, accuracy, failureRate,
 * tokensUsed, composite score), baseline before/after diffing, and Markdown/JSON reporting.
 */

export function percentile(values, p) {
	if (!values.length) return 0;
	const sorted = [...values].sort((a, b) => a - b);
	const idx = Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1));
	return sorted[idx];
}

export function median(values) {
	if (!values.length) return 0;
	const sorted = [...values].sort((a, b) => a - b);
	const mid = Math.floor(sorted.length / 2);
	return sorted.length % 2 === 0 ? (sorted[mid - 1] + sorted[mid]) / 2 : sorted[mid];
}

export function mean(values) {
	if (!values.length) return 0;
	return values.reduce((a, b) => a + b, 0) / values.length;
}

function normalizeTokens(t) {
	const prompt = Number(t?.prompt ?? 0);
	const completion = Number(t?.completion ?? 0);
	const total = Number(t?.total ?? prompt + completion);
	return { prompt, completion, total };
}

export function summarizeRun({ suite, mode, model, results, startedAt, finishedAt }) {
	const total = results.length;
	const passed = results.filter((r) => r.passed).length;
	const failed = total - passed;
	const latencies = results.map((r) => r.durationMs).filter((n) => Number.isFinite(n));
	const accuracies = results.map((r) => (typeof r.accuracy === 'number' ? r.accuracy : r.passed ? 100 : 0));
	const scores = results.map((r) => r.judgeScore).filter((n) => typeof n === 'number' && Number.isFinite(n));

	const totalTokens = results.reduce(
		(acc, r) => {
			const t = normalizeTokens(r.tokens);
			acc.prompt += t.prompt;
			acc.completion += t.completion;
			acc.total += t.total;
			return acc;
		},
		{ prompt: 0, completion: 0, total: 0 },
	);

	const byAgent = {};
	for (const row of results) {
		const key = row.agent || 'unknown';
		if (!byAgent[key]) {
			byAgent[key] = {
				total: 0,
				passed: 0,
				latencies: [],
				accuracies: [],
				scores: [],
				tokens: { prompt: 0, completion: 0, total: 0 },
			};
		}
		const bucket = byAgent[key];
		bucket.total += 1;
		if (row.passed) bucket.passed += 1;
		if (Number.isFinite(row.durationMs)) bucket.latencies.push(row.durationMs);
		bucket.accuracies.push(typeof row.accuracy === 'number' ? row.accuracy : row.passed ? 100 : 0);
		if (typeof row.judgeScore === 'number') bucket.scores.push(row.judgeScore);
		const t = normalizeTokens(row.tokens);
		bucket.tokens.prompt += t.prompt;
		bucket.tokens.completion += t.completion;
		bucket.tokens.total += t.total;
	}

	const agentSummary = Object.fromEntries(
		Object.entries(byAgent).map(([agent, data]) => {
			const taskSuccess = Number((data.passed / data.total).toFixed(4));
			const failureRate = Number(((data.total - data.passed) / data.total).toFixed(4));
			const accuracy = Number(mean(data.accuracies).toFixed(1));
			const score = Math.round(0.5 * (taskSuccess * 100) + 0.5 * accuracy);
			return [
				agent,
				{
					total: data.total,
					passed: data.passed,
					failed: data.total - data.passed,
					taskSuccess,
					passRate: taskSuccess,
					failureRate,
					accuracy,
					score,
					tokensUsed: {
						prompt: data.tokens.prompt,
						completion: data.tokens.completion,
						total: data.tokens.total,
						meanPerTurn: Math.round(data.tokens.total / data.total),
					},
					p50Ms: Math.round(percentile(data.latencies, 50)),
					p95Ms: Math.round(percentile(data.latencies, 95)),
					medianScore: data.scores.length ? Number(median(data.scores).toFixed(2)) : null,
				},
			];
		}),
	);

	const taskSuccess = total ? Number((passed / total).toFixed(4)) : 0;
	const failureRate = total ? Number((failed / total).toFixed(4)) : 0;
	const accuracy = total ? Number(mean(accuracies).toFixed(1)) : 0;
	const score = Math.round(0.5 * (taskSuccess * 100) + 0.5 * accuracy);

	return {
		suite,
		mode,
		model,
		startedAt,
		finishedAt,
		summary: {
			total,
			passed,
			failed,
			taskSuccess,
			passRate: taskSuccess,
			failureRate,
			accuracy,
			score,
			tokensUsed: {
				...totalTokens,
				meanPerTurn: total ? Math.round(totalTokens.total / total) : 0,
			},
			p50Ms: Math.round(percentile(latencies, 50)),
			p95Ms: Math.round(percentile(latencies, 95)),
			medianScore: scores.length ? Number(median(scores).toFixed(2)) : null,
		},
		byAgent: agentSummary,
		results,
	};
}

/**
 * Compares a current run against a saved baseline overall and per-agent.
 * Flags regressions on pass rate drop, accuracy/rubric drop, failure rate spike,
 * token budget spike, or p95 latency regression.
 */
export function compareToBaseline(
	current,
	baseline,
	{ maxScoreDrop = 1.0, maxAccuracyDrop = 5.0, maxLatencyRatio = 1.5, maxTokenRatio = 1.5 } = {},
) {
	if (!baseline?.summary) return { hasBaseline: false, regressions: [], deltas: {}, byAgent: {} };
	const regressions = [];
	const passDelta = Number((current.summary.taskSuccess - (baseline.summary.taskSuccess ?? baseline.summary.passRate)).toFixed(4));
	const accuracyDelta =
		typeof baseline.summary.accuracy === 'number'
			? Number((current.summary.accuracy - baseline.summary.accuracy).toFixed(1))
			: null;
	const scoreDelta =
		current.summary.medianScore !== null && baseline.summary.medianScore !== null
			? Number((current.summary.medianScore - baseline.summary.medianScore).toFixed(2))
			: null;
	const latencyRatio =
		baseline.summary.p95Ms > 0 ? Number((current.summary.p95Ms / baseline.summary.p95Ms).toFixed(2)) : null;
	const baseTokens = baseline.summary.tokensUsed?.total ?? 0;
	const curTokens = current.summary.tokensUsed?.total ?? 0;
	const tokenRatio = baseTokens > 0 ? Number((curTokens / baseTokens).toFixed(2)) : null;

	if (passDelta < 0) {
		regressions.push(
			`Task success dropped from ${((baseline.summary.taskSuccess ?? baseline.summary.passRate) * 100).toFixed(1)}% to ${(current.summary.taskSuccess * 100).toFixed(1)}%`,
		);
	}
	if (accuracyDelta !== null && accuracyDelta < -maxAccuracyDrop) {
		regressions.push(`Accuracy dropped by ${Math.abs(accuracyDelta)} pts (${baseline.summary.accuracy} -> ${current.summary.accuracy})`);
	}
	if (scoreDelta !== null && scoreDelta < -maxScoreDrop) {
		regressions.push(
			`Median quality score dropped by ${Math.abs(scoreDelta)} pts (${baseline.summary.medianScore} -> ${current.summary.medianScore})`,
		);
	}
	if (latencyRatio !== null && latencyRatio > maxLatencyRatio) {
		regressions.push(
			`p95 latency regressed ${latencyRatio}x (${baseline.summary.p95Ms}ms -> ${current.summary.p95Ms}ms)`,
		);
	}
	if (tokenRatio !== null && tokenRatio > maxTokenRatio) {
		regressions.push(`Token usage regressed ${tokenRatio}x (${baseTokens} -> ${curTokens} tokens)`);
	}

	const agentDiffs = {};
	for (const [agent, cur] of Object.entries(current.byAgent || {})) {
		const prev = baseline.byAgent?.[agent];
		if (!prev) continue;
		const prevScore = prev.score ?? Math.round((prev.passRate ?? 0) * 100);
		const deltaScore = cur.score - prevScore;
		const deltaTokens = (cur.tokensUsed?.total ?? 0) - (prev.tokensUsed?.total ?? 0);
		agentDiffs[agent] = { beforeScore: prevScore, afterScore: cur.score, deltaScore, deltaTokens };
		if (cur.taskSuccess < (prev.taskSuccess ?? prev.passRate)) {
			regressions.push(`Agent "${agent}" task success dropped (${prev.passed}/${prev.total} -> ${cur.passed}/${cur.total})`);
		}
	}

	return {
		hasBaseline: true,
		regressions,
		deltas: { passDelta, accuracyDelta, scoreDelta, latencyRatio, tokenRatio },
		byAgent: agentDiffs,
	};
}

export function formatMarkdownReport(report, comparison = null) {
	const lines = [
		`# Nomi Agent Evaluation & Benchmark Report`,
		'',
		`- **Suite:** \`${report.suite}\` | **Mode:** \`${report.mode}\` | **Model:** \`${report.model}\``,
		`- **Overall Score:** **${report.summary.score}/100**`,
		`- **Task Success:** **${report.summary.passed}/${report.summary.total}** (${(report.summary.taskSuccess * 100).toFixed(1)}%) · **Failure Rate:** ${(report.summary.failureRate * 100).toFixed(1)}%`,
		`- **Accuracy:** **${report.summary.accuracy}/100**`,
		`- **Tokens Used:** \`${report.summary.tokensUsed.total}\` total (\`${report.summary.tokensUsed.prompt}\` prompt + \`${report.summary.tokensUsed.completion}\` completion, avg \`${report.summary.tokensUsed.meanPerTurn}\`/turn)`,
		`- **Latency:** p50 \`${report.summary.p50Ms}ms\` · p95 \`${report.summary.p95Ms}ms\``,
	];
	if (report.summary.medianScore !== null) {
		lines.push(`- **Median Visual Rubric Score:** **${report.summary.medianScore} / 25**`);
	}
	if (comparison?.hasBaseline) {
		lines.push(
			`- **Baseline diff:** task success \`${comparison.deltas.passDelta >= 0 ? '+' : ''}${(comparison.deltas.passDelta * 100).toFixed(1)}%\`` +
				(comparison.deltas.accuracyDelta !== null
					? ` · accuracy \`${comparison.deltas.accuracyDelta >= 0 ? '+' : ''}${comparison.deltas.accuracyDelta}\``
					: '') +
				(comparison.deltas.scoreDelta !== null
					? ` · rubric \`${comparison.deltas.scoreDelta >= 0 ? '+' : ''}${comparison.deltas.scoreDelta}\``
					: '') +
				(comparison.deltas.tokenRatio !== null ? ` · tokens \`${comparison.deltas.tokenRatio}x\`` : '') +
				(comparison.deltas.latencyRatio !== null ? ` · p95 \`${comparison.deltas.latencyRatio}x\`` : ''),
		);
		if (comparison.regressions.length) {
			lines.push('', '## Regressions Detected', ...comparison.regressions.map((r) => `- ${r}`));
		}
	}

	lines.push(
		'',
		'## Per-Agent Scorecard',
		'',
		'| Agent | Score | Task Success | Accuracy | Failure Rate | Tokens Used | p50 | p95 | vs Baseline |',
		'|---|---:|---:|---:|---:|---:|---:|---:|---:|',
	);
	for (const [agent, stats] of Object.entries(report.byAgent)) {
		const diff = comparison?.byAgent?.[agent];
		const vsBase = diff ? `${diff.deltaScore >= 0 ? '+' : ''}${diff.deltaScore} pts` : '—';
		lines.push(
			`| \`${agent}\` | **${stats.score}** | ${stats.passed}/${stats.total} (${(stats.taskSuccess * 100).toFixed(0)}%) | ${stats.accuracy} | ${(stats.failureRate * 100).toFixed(0)}% | ${stats.tokensUsed.total} | ${stats.p50Ms}ms | ${stats.p95Ms}ms | ${vsBase} |`,
		);
	}

	lines.push('', '## Scenario Results', '', '| Scenario | Agent | Status | Accuracy | Tokens | Latency | Notes |', '|---|---|---|---:|---:|---:|---|');
	for (const row of report.results) {
		const status = row.passed ? 'PASS' : 'FAIL';
		const tokens = row.tokens?.total ?? 0;
		const notes = row.failures?.length ? row.failures.join('; ') : row.notes || 'ok';
		lines.push(
			`| \`${row.id}\` | \`${row.agent}\` | ${status} | ${row.accuracy ?? (row.passed ? 100 : 0)} | ${tokens} | ${row.durationMs}ms | ${notes.replace(/\|/g, '\\|')} |`,
		);
	}

	return lines.join('\n') + '\n';
}
