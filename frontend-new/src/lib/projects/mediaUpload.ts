export type UploadOutcome = 'ok' | 'too_large' | 'expired' | 'no_permission' | 'empty' | 'failed';

const DEFAULT_PART_BYTES = 8 * 1024 * 1024;

type Started = { upload_id: string; media_id: string; part_size: number };
type Part = { part_number: number; etag: string };

class Refused extends Error {
	constructor(readonly status: number | null) {
		super('refused');
	}
}

function outcomeOf(status: number | null): UploadOutcome {
	if (status === 413) return 'too_large';
	if (status === 401) return 'expired';
	if (status === 403) return 'no_permission';
	return 'failed';
}

export async function uploadProjectFile(projectId: string, file: File, folder: string | null, maxBytes: number | null, fetcher: typeof fetch = fetch): Promise<UploadOutcome> {
	if (file.size === 0) return 'empty';
	if (maxBytes && file.size > maxBytes) return 'too_large';
	const base = `/projects/${encodeURIComponent(projectId)}/media/upload`;

	const send = async (path: string, init: () => RequestInit) => {
		let response = await fetcher(`${base}${path}`, { method: 'POST', ...init() }).catch(() => null);
		if (response?.status === 401) {
			const renewed = await fetcher('/attachments/session', { method: 'POST' }).catch(() => null);
			if (renewed?.ok) response = await fetcher(`${base}${path}`, { method: 'POST', ...init() }).catch(() => null);
		}
		if (!response?.ok) throw new Refused(response?.status ?? null);
		return response;
	};
	const json = (body: unknown) => () => ({ headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) });

	let started: Started;
	try {
		started = (await (await send('/init', json({ name: file.name, folder: folder || undefined, content_type: file.type || undefined, size_bytes: file.size }))).json()) as Started;
	} catch (error) {
		return outcomeOf(error instanceof Refused ? error.status : null);
	}

	const partBytes = started.part_size > 0 ? started.part_size : DEFAULT_PART_BYTES;
	const fileName = encodeURIComponent(file.name);
	try {
		const parts: Part[] = [];
		for (let offset = 0, number = 1; offset < file.size; offset += partBytes, number += 1) {
			const slice = file.slice(offset, Math.min(offset + partBytes, file.size));
			const response = await send('/part', () => ({
				headers: { 'content-type': 'application/octet-stream', 'x-upload-id': started.upload_id, 'x-part-number': String(number), 'x-media-id': started.media_id, 'x-file-name': fileName },
				body: slice,
			}));
			parts.push((await response.json()) as Part);
		}
		await send('/complete', json({ upload_id: started.upload_id, media_id: started.media_id, name: file.name, folder: folder || undefined, content_type: file.type || undefined, parts }));
		return 'ok';
	} catch (error) {
		void fetcher(`${base}/abort`, { method: 'POST', ...json({ upload_id: started.upload_id, media_id: started.media_id, name: file.name })() }).catch(() => null);
		return outcomeOf(error instanceof Refused ? error.status : null);
	}
}
