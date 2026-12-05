import { idParam, ok } from '$lib/server/api';
import { withGitHub } from '$lib/server/release-api';
import { publish } from '$lib/server/releases';
import type { User } from '$lib/domain/types';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = ({ params, locals }) => withGitHub(async (gh) => ok(await publish(gh, idParam(params.id), locals.user as User)));
