import { error, json } from '@sveltejs/kit';
import { invalid, ok } from '$lib/server/api';
import { ProfileError, removeMemberAvatar, setMemberAvatar } from '$lib/server/repo';
import type { RequestHandler } from './$types';

function memberOf(locals: App.Locals): number {
	const id = locals.user?.memberId;
	if (!id) error(403, { message: 'This account has no team profile to add a picture to.' });
	return id;
}

export const PUT: RequestHandler = async ({ request, locals }) => {
	const memberId = memberOf(locals);
	const bytes = new Uint8Array(await request.arrayBuffer());
	try {
		return json({ avatarUrl: await setMemberAvatar(memberId, bytes) });
	} catch (e) {
		if (e instanceof ProfileError) return invalid({ avatar: e.message });
		throw e;
	}
};

export const DELETE: RequestHandler = async ({ locals }) => {
	await removeMemberAvatar(memberOf(locals));
	return ok();
};
