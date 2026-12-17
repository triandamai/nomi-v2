import { loadChatPage } from '$lib/server/chatPage';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({
	...(await loadChatPage(event, event.params.id)),
	v4: true,
});
