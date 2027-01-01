import { styleFolders } from '$server/folders';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async () => ({ folders: await styleFolders() });
