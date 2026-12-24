import { json } from '@sveltejs/kit';
import { themeOf } from '$lib/server/canvas/project';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => json({ theme: await themeOf(event, event.params.id) });
