import { json } from '@sveltejs/kit';
import { agentFrom, NEEDS_KEY } from '$server/agent-keys';
import { PARTS } from '$server/fill-library';
import { WrongRow } from '$server/wrong-row';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ params: { part }, request }) => {
	const agent = await agentFrom(request);
	if (!agent) return json({ message: NEEDS_KEY }, { status: 401, headers: { 'WWW-Authenticate': 'Bearer realm="sora-refs"' } });
	if (!agent.canFill) return json({ message: 'This key cannot fill the library. An admin can make one that can on the People page.' }, { status: 403 });
	if (!Object.hasOwn(PARTS, part)) return json({ message: `There is no "${part}" to fill.` }, { status: 404 });
	try {
		return json(await PARTS[part](request));
	} catch (problem) {
		if (problem instanceof WrongRow) return json({ message: problem.message }, { status: 400 });
		throw problem;
	}
};
