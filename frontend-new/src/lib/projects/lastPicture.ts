const SHELF = 'nomi-app-pictures';

const placeOf = (projectId: string) => `/projects/${encodeURIComponent(projectId)}/last-picture`;

const shelf = async () => (typeof caches === 'undefined' ? null : caches.open(SHELF).catch(() => null));

export async function keepPicture(projectId: string, path: string): Promise<boolean> {
	const kept = await shelf();
	if (!kept) return false;
	const taken = await fetch(`/projects/${encodeURIComponent(projectId)}/preview-screenshot`, {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify({ path, viewport: 'desktop' }),
	}).catch(() => null);
	if (!taken?.ok || !taken.headers.get('content-type')?.startsWith('image/')) return false;
	const picture = await taken.blob();
	return kept.put(placeOf(projectId), new Response(picture, { headers: { 'content-type': picture.type } })).then(
		() => true,
		() => false,
	);
}

export async function lastPicture(projectId: string): Promise<Blob | null> {
	const found = await (await shelf())?.match(placeOf(projectId)).catch(() => undefined);
	return found ? found.blob() : null;
}
