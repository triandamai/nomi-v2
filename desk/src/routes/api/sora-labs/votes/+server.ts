import { error, json } from '@sveltejs/kit';
import type { SoraVoteSource } from '$lib/domain/sora-labs';
import { listSoraVotes } from '$lib/server/sora-labs-repo';
import { POST as votePost } from '../vote/+server';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = (event) => votePost(event as unknown as Parameters<typeof votePost>[0]);

export const GET: RequestHandler = async ({ locals, url }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const rawSource = url.searchParams.get('source');
	const source: SoraVoteSource | undefined =
		rawSource === 'human_expert' || rawSource === 'ai_judge' ? rawSource : undefined;
	const since = url.searchParams.get('since') ?? undefined;
	const votes = await listSoraVotes({ source, since });
	return json({ total: votes.length, votes });
};
