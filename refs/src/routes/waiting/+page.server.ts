import { waitingRefs } from '$server/save-ref';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async () => ({ refs: await waitingRefs() });
