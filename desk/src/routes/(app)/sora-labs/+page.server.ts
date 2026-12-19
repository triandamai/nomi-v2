import {
	getSoraDeck,
	getSoraHealth,
	getSoraLeaderboard,
	getSoraTournament,
	listSoraReferences,
} from '$lib/server/sora-labs-repo';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, depends }) => {
	depends('desk:sora-labs');
	const user = locals.user!;

	const [health, tournament, leaderboard, goldenDeck, referencesMeta] = await Promise.all([
		getSoraHealth(),
		getSoraTournament(),
		getSoraLeaderboard('human_expert'),
		getSoraDeck({ mode: 'golden10', user }),
		listSoraReferences(),
	]);

	return {
		health,
		tournament,
		leaderboard,
		goldenDeck,
		referencesMeta,
		currentUser: user,
	};
};
