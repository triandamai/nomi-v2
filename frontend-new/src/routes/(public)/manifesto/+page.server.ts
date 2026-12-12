import { getPlatformStatus } from '$lib/server/platform';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ fetch }) => ({ status: await getPlatformStatus(fetch), now: Date.now() });
