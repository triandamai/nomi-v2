import { getJson, mustLoad } from '$lib/server/admin';
import type { PageServerLoad } from './$types';

export type PublicStorageItem = {
	name: string;
	path: string;
	folder: string;
	storage_key: string;
	public_url: string;
	content_type: string;
	size_bytes: number;
	updated_at: string | null;
};

export type PublicStorageResponse = {
	backend: string;
	bucket: string | null;
	assets_origin: string;
	prefix: string;
	total_files: number;
	total_bytes: number;
	folders: string[];
	items: PublicStorageItem[];
};

export const load: PageServerLoad = async (event) => {
	const prefix = event.url.searchParams.get('prefix')?.trim() ?? '';
	const qs = prefix ? `?prefix=${encodeURIComponent(prefix)}` : '';
	const storage = mustLoad(await getJson<PublicStorageResponse>(event, `/api/admin/storage/public${qs}`));
	return { prefix, storage };
};
