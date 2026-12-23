import { text } from '@sveltejs/kit';
import { HeavyPicture, KnownPicture, PictureProblem, readAll } from '$server/picture-problem';
import { isUploadOpen, uploadPicture } from '$server/save-ref';
import type { RequestHandler } from './$types';

const closed = () => text('This upload address was used already, or it is closed. Call save_ref again.', { status: 404 });

export const PUT: RequestHandler = async ({ params: { token }, request, platform }) => {
	try {
		if (!(await isUploadOpen(token))) return closed();
		const saving = uploadPicture(token, await readAll(request.body ?? new Blob().stream()));
		platform?.ctx?.waitUntil(saving.catch(() => {}));
		if (!(await saving)) return closed();
	} catch (problem) {
		if (problem instanceof KnownPicture) return text(problem.message, { status: 409 });
		if (problem instanceof HeavyPicture) return text(problem.message, { status: 413 });
		if (problem instanceof PictureProblem) return text(problem.message, { status: 400 });
		throw problem;
	}
	return text('The picture is saved. The design now waits until a person on the team checks it.');
};
