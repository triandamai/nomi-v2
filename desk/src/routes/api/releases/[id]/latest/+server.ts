import { idParam, ok } from '$lib/server/api';
import { withGitHub } from '$lib/server/release-api';
import { useLatest } from '$lib/server/releases';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = ({ params }) => withGitHub(async (gh) => ok(await useLatest(gh, idParam(params.id))));
