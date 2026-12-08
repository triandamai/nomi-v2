import { json } from '@sveltejs/kit';
import { idParam } from '$lib/server/api';
import { listAgentEvents } from '$lib/server/agent-tasks';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ params }) => json({ events: await listAgentEvents(idParam(params.id)) });
