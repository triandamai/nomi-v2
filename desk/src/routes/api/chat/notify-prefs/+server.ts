import { error, json } from '@sveltejs/kit';
import { z } from 'zod';
import { body, invalid, me } from '$lib/server/api';
import { zodErrors } from '$lib/server/chat-validate';
import { getNotificationPrefs, saveNotificationPrefs } from '$lib/server/push';
import type { RequestHandler } from './$types';

const prefsSchema = z.object({
	soundEnabled: z.boolean().optional(),
	soundPreset: z.enum(['knock', 'chime', 'pop', 'off']).optional(),
	notifyScope: z.enum(['all', 'mentions_dms', 'nothing']).optional(),
	muteActiveChannel: z.boolean().optional(),
	dndStart: z.string().nullable().optional(),
	dndEnd: z.string().nullable().optional(),
});

export const GET: RequestHandler = async ({ locals }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	return json({ prefs: await getNotificationPrefs(memberId) });
};

export const PATCH: RequestHandler = async ({ locals, request }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const parsed = prefsSchema.safeParse(await body(request));
	if (!parsed.success) return invalid(zodErrors(parsed.error));
	const prefs = await saveNotificationPrefs(memberId, parsed.data);
	return json({ prefs });
};
