import { text } from '@sveltejs/kit';
import { KnownPicture, MOST_BYTES, PictureProblem, TOO_BIG } from '$server/picture-problem';
import { uploadPicture } from '$server/save-ref';
import type { RequestHandler } from './$types';

export const PUT: RequestHandler = async ({ params, request }) => {
	const bytes = new Uint8Array(await request.arrayBuffer());
	if (bytes.length > MOST_BYTES) return text(TOO_BIG, { status: 413 });
	try {
		if (!(await uploadPicture(params.token, bytes))) return text('This upload address was used already, or it is closed. Call save_ref again.', { status: 404 });
	} catch (problem) {
		if (problem instanceof PictureProblem) return text(problem.message, { status: problem instanceof KnownPicture ? 409 : 400 });
		throw problem;
	}
	return text('The picture is saved. The design now waits until a person on the team checks it.');
};
