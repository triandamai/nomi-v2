import { error, json } from '@sveltejs/kit';
import { body } from '$lib/server/api';
import { hasBearer } from '$lib/server/bearer';
import { checkSignIn, REFUSAL_STATUS } from '$lib/server/sign-in-check';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request }) => {
	if (!hasBearer(request, process.env.DESK_SIGN_IN_KEY)) error(401, { message: 'This address is only for sites that have its key.' });
	const { email, password } = await body(request);
	const answer = await checkSignIn(typeof email === 'string' ? email : '', typeof password === 'string' ? password : '');
	return json(answer, { status: 'refused' in answer ? REFUSAL_STATUS[answer.refused] : 200 });
};
