import { json } from '@sveltejs/kit';
import { idParam, ok } from '$lib/server/api';
import { withGitHub } from '$lib/server/release-api';
import { getRelease, pipeline } from '$lib/server/releases';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ params }) =>
	withGitHub(async (gh) => {
		const id = idParam(params.id);
		if (!(await getRelease(id))) return json({ message: 'Not found.' }, { status: 404 });
		return ok(await pipeline(gh, id));
	});
