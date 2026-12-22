import { error, json } from '@sveltejs/kit';
import type { SoraVoteSource } from '$lib/domain/sora-labs';
import { getSoraLeaderboard, getSoraTournament, listSoraVotes } from '$lib/server/sora-labs-repo';
import { approvedLessons } from '$lib/server/sora-lessons';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, url }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const rawSource = url.searchParams.get('source');
	const source: SoraVoteSource | undefined =
		rawSource === 'human_expert' || rawSource === 'ai_judge' ? rawSource : undefined;
	const since = url.searchParams.get('since') ?? undefined;

	const [votes, lb, tournament, lessons] = await Promise.all([
		listSoraVotes({ source, since }),
		getSoraLeaderboard('all'),
		getSoraTournament(),
		approvedLessons(),
	]);

	return json({
		ok: true,
		pulled_at: new Date().toISOString(),
		votes: votes.map((v) => ({ ...v, timestamp: v.voted_at })),
		human_rankings: lb.human_rankings,
		ai_rankings: lb.ai_rankings,
		coach_digest: lb.coach_digest,
		tournament,
		approved_lessons: lessons,
	});
};
