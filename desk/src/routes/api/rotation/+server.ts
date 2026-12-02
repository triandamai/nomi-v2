import { actorName, body, invalid, me, ok, requireAdmin } from '$lib/server/api';
import { ensureRotation, getSettings, loadWorkspace, log, reflowRotation, updateSettings } from '$lib/server/repo';
import type { RequestHandler } from './$types';

/** Fill the @nomibuild rotation ahead now. */
export const POST: RequestHandler = async () => ok({ made: await ensureRotation() });

/** Change who is in the rotation and in which order (admins). Future slots still without a topic move to the new owner. */
export const PUT: RequestHandler = async ({ request, locals }) => {
	requireAdmin(locals);
	const { order } = await body(request);
	const ws = await loadWorkspace();
	const ids = new Set(ws.members.filter((m) => m.active).map((m) => m.id));
	if (!Array.isArray(order) || !order.length || order.some((x) => !ids.has(x as number)) || new Set(order).size !== order.length)
		return invalid({ order: 'Pick each person at most once.' });
	await updateSettings({ rotation: order as number[] });
	await reflowRotation();
	const s = await getSettings();
	const names = s.rotation.map((id) => ws.members.find((m) => m.id === id)?.name).join(' → ');
	await log(me(locals), `${actorName(locals)} changed the @nomibuild rotation: ${names}`, '/channels');
	return ok();
};
