import fs from 'node:fs';
import path from 'node:path';

export const BUDGET_LIMITS = {
	libraryTotalMaxBytes: 800_000,
	libraryFileMaxBytes: 16_000,
	designCoreMaxBytes: 2_500,
};

const EPS = 1e-9;

function collectMarkdownFiles(dirPath) {
	if (!fs.existsSync(dirPath)) {
		return [];
	}
	const files = [];
	const stack = [dirPath];
	while (stack.length > 0) {
		const current = stack.pop();
		const entries = fs.readdirSync(current, { withFileTypes: true });
		for (const entry of entries) {
			const fullPath = path.join(current, entry.name);
			if (entry.isDirectory()) {
				stack.push(fullPath);
			} else if (entry.isFile() && entry.name.endsWith('.md')) {
				files.push(fullPath);
			}
		}
	}
	files.sort();
	return files;
}

function extractDesignCore(raw) {
	const normalized = raw.replace(/^\uFEFF/, '').replace(/\r\n/g, '\n');
	if (!normalized.startsWith('---\n')) {
		return normalized.trim();
	}
	const rest = normalized.slice(4);
	if (rest.startsWith('---\n')) {
		return rest.slice(4).trim();
	}
	const endIdx = rest.indexOf('\n---\n');
	if (endIdx === -1) {
		return normalized.trim();
	}
	return rest.slice(endIdx + 5).trim();
}

/**
 * Measures prompt and skill library byte sizes against Sora's hard budget ceilings.
 */
export function measureBudget(repoRoot) {
	const root = path.resolve(repoRoot);
	const libraryDir = path.join(root, 'backend/crates/nomi-agent-design/library');
	const designPath = path.join(root, 'backend/crates/nomi-soul/seed/agents/design.md');
	const failures = [];

	const mdFiles = collectMarkdownFiles(libraryDir);
	let libraryTotalBytes = 0;
	let libraryMaxFileBytes = 0;
	let libraryMaxFilePath = null;
	const oversizedFiles = [];

	if (mdFiles.length === 0) {
		failures.push(`No markdown files found under ${libraryDir}`);
	}

	for (const filePath of mdFiles) {
		const bytes = fs.statSync(filePath).size;
		const relPath = path.relative(root, filePath);
		libraryTotalBytes += bytes;
		if (bytes > libraryMaxFileBytes) {
			libraryMaxFileBytes = bytes;
			libraryMaxFilePath = relPath;
		}
		if (bytes > BUDGET_LIMITS.libraryFileMaxBytes) {
			oversizedFiles.push({ path: relPath, bytes });
		}
	}

	if (libraryTotalBytes > BUDGET_LIMITS.libraryTotalMaxBytes) {
		failures.push(
			`Library total ${libraryTotalBytes} bytes exceeds ${BUDGET_LIMITS.libraryTotalMaxBytes} byte limit`,
		);
	}
	if (oversizedFiles.length > 0) {
		failures.push(
			`${oversizedFiles.length} library file(s) exceed ${BUDGET_LIMITS.libraryFileMaxBytes} bytes (max: ${libraryMaxFilePath} = ${libraryMaxFileBytes})`,
		);
	}

	let designBytes = 0;
	let designRawBytes = 0;
	if (!fs.existsSync(designPath)) {
		failures.push(`Missing design soul file at ${designPath}`);
	} else {
		const raw = fs.readFileSync(designPath, 'utf8');
		designRawBytes = Buffer.byteLength(raw, 'utf8');
		designBytes = Buffer.byteLength(extractDesignCore(raw), 'utf8');
		if (designBytes > BUDGET_LIMITS.designCoreMaxBytes) {
			failures.push(
				`design.md core ${designBytes} bytes exceeds ${BUDGET_LIMITS.designCoreMaxBytes} byte limit`,
			);
		}
	}

	return {
		passed: failures.length === 0,
		libraryTotalBytes,
		libraryTotalLimit: BUDGET_LIMITS.libraryTotalMaxBytes,
		libraryMaxFileBytes,
		libraryMaxFilePath,
		libraryFileLimit: BUDGET_LIMITS.libraryFileMaxBytes,
		libraryFileCount: mdFiles.length,
		oversizedFiles,
		designBytes,
		designRawBytes,
		designLimit: BUDGET_LIMITS.designCoreMaxBytes,
		failures,
	};
}

function hashSeed(seed) {
	const str = String(seed ?? 42);
	let h = 2166136261;
	for (let i = 0; i < str.length; i++) {
		h ^= str.charCodeAt(i);
		h = Math.imul(h, 16777619);
	}
	return h >>> 0;
}

function createPrng(seed) {
	let state = hashSeed(seed) || 1;
	return () => {
		state = (state + 0x6d2b79f5) | 0;
		let t = Math.imul(state ^ (state >>> 15), 1 | state);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
	};
}

function normalizeRunMap(run) {
	const map = new Map();
	if (!run) return map;
	const list = Array.isArray(run) ? run : Array.isArray(run.results) ? run.results : Array.isArray(run.scenarios) ? run.scenarios : null;
	if (list) {
		for (const item of list) {
			const id = item?.scenarioId ?? item?.id;
			if (id) map.set(id, item);
		}
		return map;
	}
	if (typeof run === 'object') {
		for (const [key, item] of Object.entries(run)) {
			if (key === 'genId' || key === 'role' || key === 'label') continue;
			if (item && typeof item === 'object') {
				const id = item.scenarioId ?? item.id ?? key;
				map.set(id, item);
			}
		}
	}
	return map;
}

const FORBIDDEN_KEYS = new Set(['genId', 'generationId', 'role', 'condition', 'source', 'runId', 'label']);

function escapeRegExp(str) {
	return str.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function buildRedactor(extraIds) {
	const tokens = ['gen-\\d+(?:-[a-z0-9-]+)?', 'baseline', 'candidate'];
	for (const id of extraIds) {
		if (typeof id === 'string' && id.trim()) {
			tokens.push(escapeRegExp(id.trim()));
		}
	}
	return new RegExp(`\\b(?:${tokens.join('|')})\\b`, 'gi');
}

function sanitizeValue(value, redactor) {
	if (typeof value === 'string') {
		return value.replace(redactor, '[redacted]');
	}
	if (Array.isArray(value)) {
		return value.map((item) => sanitizeValue(item, redactor));
	}
	if (value && typeof value === 'object') {
		const out = {};
		for (const [k, v] of Object.entries(value)) {
			if (FORBIDDEN_KEYS.has(k)) continue;
			out[k] = sanitizeValue(v, redactor);
		}
		return out;
	}
	return value;
}

function buildBlindSide(entry, pairId, sideLabel, redactor) {
	const rawPath = entry.artifactPath ?? entry.path ?? '';
	const ext = rawPath ? path.extname(rawPath) || '.bin' : '';
	const blindArtifactPath = ext ? `pairs/${pairId}/${sideLabel}${ext}` : undefined;
	const clean = sanitizeValue(entry, redactor);
	delete clean.artifactPath;
	delete clean.path;
	return {
		side: sideLabel,
		...(blindArtifactPath ? { artifactPath: blindArtifactPath } : {}),
		...(clean.modality ? { modality: clean.modality } : {}),
		...(clean.content !== undefined ? { content: clean.content } : {}),
		...(clean.preview !== undefined ? { preview: clean.preview } : {}),
		...(clean.meta !== undefined ? { meta: clean.meta } : {}),
		...(clean.diagnostics !== undefined ? { diagnostics: clean.diagnostics } : {}),
	};
}

/**
 * Builds a deterministically shuffled, label-stripped A/B blind comparison packet and reveal key.
 */
export function buildBlindPairs(baselineRun, candidateRun, seed = 42) {
	const baselineMap = normalizeRunMap(baselineRun);
	const candidateMap = normalizeRunMap(candidateRun);
	const commonIds = [...baselineMap.keys()].filter((id) => candidateMap.has(id)).sort();
	const rng = createPrng(seed);

	const extraIds = [baselineRun?.genId, candidateRun?.genId];
	const redactor = buildRedactor(extraIds);

	const orderedIds = [...commonIds];
	for (let i = orderedIds.length - 1; i > 0; i--) {
		const j = Math.floor(rng() * (i + 1));
		[orderedIds[i], orderedIds[j]] = [orderedIds[j], orderedIds[i]];
	}

	const pairs = [];
	const revealPairs = {};

	orderedIds.forEach((scenarioId, index) => {
		const pairId = `pair-${String(index + 1).padStart(2, '0')}`;
		const baseItem = baselineMap.get(scenarioId);
		const candItem = candidateMap.get(scenarioId);
		const candidateFirst = rng() < 0.5;

		const roleA = candidateFirst ? 'candidate' : 'baseline';
		const roleB = candidateFirst ? 'baseline' : 'candidate';
		const itemA = candidateFirst ? candItem : baseItem;
		const itemB = candidateFirst ? baseItem : candItem;

		pairs.push({
			pairId,
			scenarioId,
			modality: baseItem.modality ?? candItem.modality ?? null,
			prompt: sanitizeValue(baseItem.prompt ?? candItem.prompt ?? null, redactor),
			A: buildBlindSide(itemA, pairId, 'A', redactor),
			B: buildBlindSide(itemB, pairId, 'B', redactor),
		});

		revealPairs[pairId] = {
			scenarioId,
			A: roleA,
			B: roleB,
			baselineGenId: baselineRun?.genId ?? null,
			candidateGenId: candidateRun?.genId ?? null,
			sourcePaths: {
				A: itemA.artifactPath ?? itemA.path ?? null,
				B: itemB.artifactPath ?? itemB.path ?? null,
			},
		};
	});

	return {
		seed,
		pairs,
		revealKey: {
			seed,
			pairs: revealPairs,
		},
	};
}

function roundMetric(value) {
	return Number(value.toFixed(6));
}

/**
 * Unblinds pairwise votes using the reveal key and computes win rate and per-axis deltas.
 */
export function unblindVotes(votes, revealKey) {
	const pairMap = revealKey?.pairs ?? {};
	let candidateWins = 0;
	let baselineWins = 0;
	let ties = 0;
	const axisAccumulator = new Map();
	const resolvedVotes = [];

	for (const vote of votes) {
		const mapping = pairMap[vote.pairId];
		if (!mapping) {
			throw new Error(`Unknown pairId in vote: ${vote.pairId}`);
		}

		const winnerSide = vote.winner;
		let winnerRole = 'tie';
		if (winnerSide === 'A' || winnerSide === 'B') {
			winnerRole = mapping[winnerSide];
		} else if (winnerSide !== 'tie') {
			throw new Error(`Invalid winner value "${winnerSide}" for ${vote.pairId}`);
		}

		if (winnerRole === 'candidate') candidateWins += 1;
		else if (winnerRole === 'baseline') baselineWins += 1;
		else ties += 1;

		const candidateSide = mapping.A === 'candidate' ? 'A' : 'B';
		const baselineSide = candidateSide === 'A' ? 'B' : 'A';
		const axesA = vote.axes?.A ?? vote.scoresA;
		const axesB = vote.axes?.B ?? vote.scoresB;
		const candidateAxes = candidateSide === 'A' ? axesA : axesB;
		const baselineAxes = baselineSide === 'A' ? axesA : axesB;

		const voteAxisDeltas = {};
		if (candidateAxes && baselineAxes) {
			const axisNames = new Set([...Object.keys(candidateAxes), ...Object.keys(baselineAxes)]);
			for (const axis of axisNames) {
				const cVal = Number(candidateAxes[axis]);
				const bVal = Number(baselineAxes[axis]);
				if (Number.isFinite(cVal) && Number.isFinite(bVal)) {
					const delta = cVal - bVal;
					voteAxisDeltas[axis] = roundMetric(delta);
					const prev = axisAccumulator.get(axis) ?? { sumDelta: 0, count: 0 };
					prev.sumDelta += delta;
					prev.count += 1;
					axisAccumulator.set(axis, prev);
				}
			}
		}

		resolvedVotes.push({
			pairId: vote.pairId,
			scenarioId: mapping.scenarioId,
			winnerSide,
			winnerRole,
			axisDeltas: voteAxisDeltas,
		});
	}

	const totalPairs = resolvedVotes.length;
	const winRate = totalPairs > 0 ? roundMetric(candidateWins / totalPairs) : 0;
	const axisDeltas = {};
	for (const [axis, acc] of axisAccumulator.entries()) {
		axisDeltas[axis] = acc.count > 0 ? roundMetric(acc.sumDelta / acc.count) : 0;
	}

	return {
		totalPairs,
		candidateWins,
		baselineWins,
		ties,
		winRate,
		axisDeltas,
		resolvedVotes,
	};
}

/**
 * Evaluates all Keep-or-Revert promotion rules for a candidate generation, including optional Tier-1 expert gating.
 */
export function evaluatePromotion({
	baseline,
	candidate,
	blindSummary,
	staticGatesOk,
	budget,
	expertSummary,
	minExpertVotes = 3,
}) {
	const reasons = [];

	const rule1Static = staticGatesOk === true;
	if (!rule1Static) {
		reasons.push('Rule 1 failed: staticGatesOk must be true');
	}

	const zeroDiagOk = candidate.zeroDiagRate >= baseline.zeroDiagRate - EPS;
	const zeroWeedOk = candidate.zeroWeedRate >= baseline.zeroWeedRate - EPS;
	const rule2Deterministic = zeroDiagOk && zeroWeedOk;
	if (!zeroDiagOk) {
		reasons.push(
			`Rule 2 failed: zeroDiagRate regressed (${candidate.zeroDiagRate} < ${baseline.zeroDiagRate})`,
		);
	}
	if (!zeroWeedOk) {
		reasons.push(
			`Rule 2 failed: zeroWeedRate regressed (${candidate.zeroWeedRate} < ${baseline.zeroWeedRate})`,
		);
	}

	const trainDelta = candidate.trainMean - baseline.trainMean;
	const blindWinRate = blindSummary ? blindSummary.winRate : null;
	const trainUpliftOk = trainDelta >= 0.5 - EPS;
	const blindWinOk = blindWinRate !== null && blindWinRate >= 0.65 - EPS;
	const rule3Uplift = trainUpliftOk || blindWinOk;
	if (!rule3Uplift) {
		reasons.push(
			`Rule 3 failed: trainDelta (${roundMetric(trainDelta)}) < 0.5 and blind winRate (${blindWinRate ?? 'n/a'}) < 0.65`,
		);
	}

	const holdoutDelta = candidate.holdoutMean - baseline.holdoutMean;
	const rule4Holdout = holdoutDelta >= -0.2 - EPS;
	if (!rule4Holdout) {
		reasons.push(
			`Rule 4 failed: holdoutDelta (${roundMetric(holdoutDelta)}) < -0.2 (overfitting detected)`,
		);
	}

	const budgetOk = Boolean(budget && budget.passed === true);
	const tokenOk = candidate.tokenRatio <= 1.1 + EPS;
	const rule5Budget = budgetOk && tokenOk;
	if (!budgetOk) {
		const detail = budget?.failures?.length ? `: ${budget.failures.join('; ')}` : '';
		reasons.push(`Rule 5 failed: byte budget check failed${detail}`);
	}
	if (!tokenOk) {
		reasons.push(`Rule 5 failed: tokenRatio (${candidate.tokenRatio}) > 1.10`);
	}

	const hasExpertSummary =
		expertSummary !== null &&
		expertSummary !== undefined &&
		typeof expertSummary === 'object' &&
		expertSummary.candidate &&
		expertSummary.baseline &&
		expertSummary.totalVotes !== undefined;

	let rule6Experts = true;
	let expertMuDelta = null;
	let expertVotes = null;

	if (hasExpertSummary) {
		const minVotes = Number.isFinite(Number(minExpertVotes)) ? Number(minExpertVotes) : 3;
		expertVotes = Number(expertSummary.totalVotes);
		const candMu = Number(expertSummary.candidate.mu);
		const baseMu = Number(expertSummary.baseline.mu);
		expertMuDelta = roundMetric(candMu - baseMu);

		const enoughVotes = Number.isFinite(expertVotes) && expertVotes >= minVotes;
		const ratingOk = Number.isFinite(candMu) && Number.isFinite(baseMu) && candMu >= baseMu - EPS;
		rule6Experts = enoughVotes && ratingOk;

		if (!enoughVotes) {
			reasons.push(
				`Rule 6 failed: Tier-1 expert votes (${expertSummary.totalVotes}) < ${minVotes}`,
			);
		}
		if (!ratingOk) {
			reasons.push(
				`Rule 6 failed: Tier-1 expert candidate mu (${candMu}) < baseline mu (${baseMu})`,
			);
		}
	}

	const passed = reasons.length === 0;
	return {
		decision: passed ? 'KEEP' : 'REVERT',
		passed,
		reasons,
		checks: {
			staticGates: rule1Static,
			zeroRegression: rule2Deterministic,
			trainOrBlindUplift: rule3Uplift,
			holdoutNonRegression: rule4Holdout,
			budgetAndTokens: rule5Budget,
			...(hasExpertSummary ? { teamExperts: rule6Experts } : {}),
		},
		metrics: {
			trainDelta: roundMetric(trainDelta),
			holdoutDelta: roundMetric(holdoutDelta),
			blindWinRate,
			tokenRatio: candidate.tokenRatio,
			...(hasExpertSummary ? { expertMuDelta, expertVotes } : {}),
		},
	};
}

/**
 * Appends a single generation decision record to the JSONL experiment log.
 */
export function appendExperimentLog(logPath, entry) {
	const record = {
		timestamp: new Date().toISOString(),
		...entry,
	};
	fs.mkdirSync(path.dirname(logPath), { recursive: true });
	fs.appendFileSync(logPath, `${JSON.stringify(record)}\n`, 'utf8');
	return record;
}

/**
 * Renders a Markdown ledger table from experiment log entries or JSONL text.
 */
export function renderLedgerMarkdown(entriesOrJsonl) {
	const entries =
		typeof entriesOrJsonl === 'string'
			? entriesOrJsonl
					.split('\n')
					.map((line) => line.trim())
					.filter(Boolean)
					.map((line) => JSON.parse(line))
			: entriesOrJsonl;

	const header = [
		'| Gen ID | Decision | Train Mean (Delta) | Holdout Mean (Delta) | Blind Win | Token Ratio | Notes |',
		'|---|---|---|---|---|---|---|',
	];

	const rows = entries.map((e) => {
		const trainDelta = e.trainDelta !== undefined ? `${e.trainDelta >= 0 ? '+' : ''}${e.trainDelta}` : 'n/a';
		const holdoutDelta = e.holdoutDelta !== undefined ? `${e.holdoutDelta >= 0 ? '+' : ''}${e.holdoutDelta}` : 'n/a';
		const win = e.winRate !== undefined && e.winRate !== null ? `${(e.winRate * 100).toFixed(1)}%` : 'n/a';
		const ratio = e.tokenRatio !== undefined ? e.tokenRatio.toFixed(2) : 'n/a';
		const notes = Array.isArray(e.reasons) && e.reasons.length > 0 ? e.reasons.join('; ') : e.notes ?? '';
		return `| ${e.genId ?? 'unknown'} | ${e.decision ?? 'UNKNOWN'} | ${e.trainMean ?? 'n/a'} (${trainDelta}) | ${e.holdoutMean ?? 'n/a'} (${holdoutDelta}) | ${win} | ${ratio} | ${notes} |`;
	});

	return [...header, ...rows].join('\n');
}
