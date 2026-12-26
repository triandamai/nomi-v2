import { error, isRedirect } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import type { Preferences } from '$lib/adapters/api';
import { apiFetch } from '$lib/server/api';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('app:preferences');
	const response = await apiFetch(event, '/api/preferences').catch((failure: unknown) => {
		if (isRedirect(failure)) throw failure;
		return null;
	});
	if (!response?.ok) error(503, { message: m.general_load_failed() });
	return { title: m.settings_preferences(), v4: true, preferences: (await response.json()) as Preferences };
};
