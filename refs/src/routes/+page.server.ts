import { loadWall } from '$server/load-wall';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = ({ url }) => loadWall(url.searchParams);
