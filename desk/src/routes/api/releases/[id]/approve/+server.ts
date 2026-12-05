import { idParam, ok } from '$lib/server/api';
import { releaseErrors } from '$lib/server/release-api';
import { approve } from '$lib/server/releases';
import type { User } from '$lib/domain/types';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = ({ params, locals }) => releaseErrors(async () => ok(await approve(idParam(params.id), locals.user as User)));
