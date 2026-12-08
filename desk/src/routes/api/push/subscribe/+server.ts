import { error, json } from '@sveltejs/kit';
import { z } from 'zod';
import { body, invalid } from '$lib/server/api';
import { zodErrors } from '$lib/server/chat-validate';
import { countPushSubscriptions, deletePushSubscription, savePushSubscription } from '$lib/server/push';
import type { RequestHandler } from './$types';

const subscribeSchema = z.object({
	endpoint: z.string().url().max(2000),
	keys: z.object({
		p256dh: z.string().min(10).max(500),
		auth: z.string().min(6).max(200),
	}),
});

export const POST: RequestHandler = async ({ locals, request }) => {
	const user = locals.user;
	if (!user || !user.memberId) error(401, { message: 'Sign in required.' });
	const parsed = subscribeSchema.safeParse(await body(request));
	if (!parsed.success) return invalid(zodErrors(parsed.error));

	await savePushSubscription(
		user.id,
		user.memberId,
		{
			endpoint: parsed.data.endpoint,
			p256dh: parsed.data.keys.p256dh,
			auth: parsed.data.keys.auth,
		},
		request.headers.get('user-agent') ?? '',
	);
	return json({ ok: true, subscribedCount: await countPushSubscriptions(user.id) }, { status: 201 });
};

export const DELETE: RequestHandler = async ({ locals, request }) => {
	const user = locals.user;
	if (!user) error(401, { message: 'Sign in required.' });
	const raw = await body(request);
	const endpoint = typeof raw.endpoint === 'string' ? raw.endpoint : '';
	if (!endpoint) error(400, { message: 'Missing endpoint.' });
	await deletePushSubscription(user.id, endpoint);
	return json({ ok: true, subscribedCount: await countPushSubscriptions(user.id) });
};
