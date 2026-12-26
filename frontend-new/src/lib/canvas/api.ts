import type { ProjectMediaList } from '$lib/adapters/api';
import type { Look, SaveAnswer } from './edits';
import { NOT_MADE, type EditingApi, type Shelf } from './editing.svelte';
import type { Theme } from './theme';

const UNREACHABLE = 0;

async function answered<T>(asked: Promise<Response>): Promise<T | { failed: number }> {
	const response = await asked.catch(() => null);
	if (!response?.ok) return { failed: response?.status ?? UNREACHABLE };
	return ((await response.json().catch(() => null)) as T | null) ?? { failed: response.status };
}

const LONGEST_WAIT_MS = 5 * 60_000;

type Asked = { id: string; path: string; state: 'waiting' | 'made' | 'failed' };
type Pictures = Shelf & { pictures: Asked[] };
type OnPictureChange = (listener: (id: string) => void) => () => void;

export function editingApi(projectId: () => string, onPictureChange: OnPictureChange = () => () => {}): EditingApi {
	const project = () => `/projects/${encodeURIComponent(projectId())}`;
	const post = (path: string, body: unknown) => fetch(`${project()}/${path}`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) });
	const shelf = async () => {
		const pictures = await answered<Pictures>(fetch(`${project()}/pictures`));
		return 'failed' in pictures ? null : pictures;
	};
	const settled = (id: string) =>
		new Promise<Asked | null>((resolve) => {
			const finish = (picture: Asked | null) => {
				stop();
				clearTimeout(tooLong);
				resolve(picture);
			};
			const see = async () => {
				const picture = (await shelf())?.pictures.find((one) => one.id === id);
				if (picture && picture.state !== 'waiting') finish(picture);
			};
			const stop = onPictureChange((changed) => {
				if (!changed || changed === id) void see();
			});
			const tooLong = setTimeout(() => finish(null), LONGEST_WAIT_MS);
			void see();
		});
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
		shelf,
		makePicture: async (wish) => {
			const asked = await answered<Asked>(post('pictures', wish));
			if ('failed' in asked) return asked;
			const picture = await settled(asked.id);
			return picture?.state === 'made' ? { src: picture.path.replace(/^(static|public)/, '') } : { failed: NOT_MADE };
		},
		pictures: async () => {
			const media = await answered<ProjectMediaList>(fetch(`${project()}/media?category=image`));
			return 'failed' in media ? [] : media.items.flatMap((item) => (item.public_url && !item.is_folder ? [{ id: item.id, name: item.name, url: item.public_url }] : []));
		},
	};
}
