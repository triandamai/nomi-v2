import { error, json } from '@sveltejs/kit';
import { normalizePrSnapshot, syncPullRequestToIssues, trackUntrackedPr, verifyGitHubWebhookSignature } from '$lib/server/github-pr-sync';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request }) => {
	const secret = process.env.DESK_GITHUB_WEBHOOK_SECRET?.trim() ?? '';
	if (!secret) error(503, { message: 'GitHub webhook secret is not configured.' });

	const rawBody = await request.text();
	const sig = request.headers.get('x-hub-signature-256');
	if (!verifyGitHubWebhookSignature(rawBody, sig, secret)) {
		error(401, { message: 'Invalid webhook signature.' });
	}

	const event = request.headers.get('x-github-event') ?? '';
	if (event === 'ping') return json({ ok: true, pong: true });
	if (event !== 'pull_request') return json({ ok: true, ignored: event });

	const payload = JSON.parse(rawBody) as { pull_request?: Record<string, any> };
	const snap = payload.pull_request ? normalizePrSnapshot(payload.pull_request) : null;
	if (!snap) return json({ ok: true, matchedKeys: [], updatedCount: 0 });

	const result = await syncPullRequestToIssues(snap);
	if (result.matchedKeys.length) return json({ ok: true, ...result });
	const untracked = await trackUntrackedPr(snap);
	return json({ ok: true, ...result, untracked });
};
