import { THEME_COOKIE } from '$lib/theme';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ cookies }) => ({
	theme: cookies.get(THEME_COOKIE) === 'dark' ? ('dark' as const) : ('light' as const),
});
