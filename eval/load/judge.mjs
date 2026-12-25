const SLOWEST_PAGE_MS = 1000;

export function at(share, numbers) {
	const sorted = [...numbers].sort((a, b) => a - b);
	return sorted.length ? sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * share) - 1)] : null;
}

export function judge({ agents, builds, opens, atOnce, killed, refused }) {
	const problems = [];
	const unfinished = builds.filter(({ seconds }) => seconds === null).map(({ id }) => id);
	if (unfinished.length > 0) problems.push(`${unfinished.length} of ${builds.length} builds did not finish: ${unfinished.join(', ')}`);
	const slow = at(0.95, opens);
	if (slow === null) problems.push('no page was opened during the run');
	else if (slow > SLOWEST_PAGE_MS) problems.push(`pages opened in ${Math.round(slow)} ms (95 of 100), over ${SLOWEST_PAGE_MS} ms`);
	if (atOnce < agents) problems.push(`only ${atOnce} of ${agents} agents worked at the same time`);
	if (!killed) problems.push('no server was killed');
	if (refused === 0) problems.push('the provider never refused a call');
	return problems;
}
