import type { ProjectMediaList } from '$lib/adapters/api';
import type { Look, SaveAnswer } from './edits';
import type { EditingApi } from './editing.svelte';
import type { Theme } from './theme';

const UNREACHABLE = 0;

async function answered<T>(asked: Promise<Response>): Promise<T | { failed: number }> {
	const response = await asked.catch(() => null);
	if (!response?.ok) return { failed: response?.status ?? UNREACHABLE };
	return ((await response.json().catch(() => null)) as T | null) ?? { failed: response.status };
}

export function editingApi(projectId: () => string): EditingApi {
	const project = () => `/projects/${encodeURIComponent(projectId())}`;
	const post = (path: string, body: unknown) => fetch(`${project()}/${path}`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) });
	return {
		look: async (asked) => {
			const look = await answered<Look>(post('edits/look', asked));
			return 'failed' in look ? null : look;
		},
		theme: async () => {
			const answer = await answered<{ theme: Theme | null }>(fetch(`${project()}/edits/theme`));
			return 'failed' in answer ? null : answer.theme;
		},
		save: (page, edits) => answered<SaveAnswer>(post('edits', { page, edits })),
		addPicture: (chosen, from) => {
			const form = new FormData();
			form.set(typeof chosen === 'string' ? 'media' : 'file', chosen);
			form.set('from', from);
			return answered<{ src: string }>(fetch(`${project()}/edits/picture`, { method: 'POST', body: form }));
		},
		pictures: async () => {
			const media = await answered<ProjectMediaList>(fetch(`${project()}/media?category=image`));
			return 'failed' in media ? [] : media.items.flatMap((item) => (item.public_url && !item.is_folder ? [{ id: item.id, name: item.name, url: item.public_url }] : []));
		},
	};
}
