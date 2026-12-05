import { json } from '@sveltejs/kit';
import { ok } from '$lib/server/api';
import { withGitHub } from '$lib/server/release-api';
import { nativeVersionOptions } from '$lib/server/releases';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ url }) => {
	const environment = url.searchParams.get('environment');
	if (environment !== 'staging' && environment !== 'production') return json({ message: 'Pick staging or production.' }, { status: 400 });
	return withGitHub(async (gh) => ok({ suggestions: await nativeVersionOptions(gh, environment) }));
};
