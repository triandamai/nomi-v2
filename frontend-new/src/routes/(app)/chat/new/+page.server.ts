import { m } from '$lib/paraglide/messages';
import * as chat from '$lib/server/chat';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({
	v4: true,
	title: m.nav_new_chat(),
	models: await chat.modelOptions(event),
	draft: (event.url.searchParams.get('q') ?? '').slice(0, 2000),
});
