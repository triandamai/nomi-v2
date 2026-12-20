import { createClient } from 'nomi-relay';
import { PUBLIC_NOMI_KEY, PUBLIC_NOMI_URL } from '$app/env/public';
import type { Database } from '#lib/nomi.types.ts';

export const nomi = createClient<Database>(PUBLIC_NOMI_URL, PUBLIC_NOMI_KEY);
