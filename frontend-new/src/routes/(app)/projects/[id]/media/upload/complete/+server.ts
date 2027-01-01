import { forwardMediaPart } from '$lib/server/mediaParts';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = (event) => forwardMediaPart(event, 'complete');
