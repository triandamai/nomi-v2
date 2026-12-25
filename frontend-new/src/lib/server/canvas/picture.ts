import type { ProjectDetail, ProjectMediaList } from '$lib/adapters/api';
import { apiFetch, type ApiEvent } from '$lib/server/api';

const PICTURE_MAX = 10 * 1024 * 1024;
const ENDINGS: Record<string, string> = { 'image/png': 'png', 'image/jpeg': 'jpg', 'image/webp': 'webp', 'image/gif': 'gif', 'image/avif': 'avif', 'image/svg+xml': 'svg' };

type Refusal = { status: number };
type Picture = { name: string; type: string; bytes: ArrayBuffer };

const at = (id: string) => `/api/projects/${encodeURIComponent(id)}`;

async function fromMedia(event: ApiEvent, id: string, media: string): Promise<Picture | null> {
	const response = await apiFetch(event, `${at(id)}/media?category=image`);
	const item = response.ok ? ((await response.json()) as ProjectMediaList).items.find((one) => one.id === media) : undefined;
	const file = item?.public_url?.startsWith('/hooks/') ? await apiFetch(event, `/api${item.public_url}`) : null;
	return item && file?.ok ? { name: item.name, type: item.content_type, bytes: await file.arrayBuffer() } : null;
}

function homeOf(paths: string[], from: string): { folder: string; address: string } {
	if (paths.some((path) => /^svelte\.config\.\w+$/.test(path))) return { folder: 'static/images', address: '/images' };
	if (paths.includes('package.json')) return { folder: 'public/images', address: '/images' };
	return { folder: 'images', address: `${'../'.repeat(from.split('/').length - 1)}images` };
}

function freeName(paths: string[], folder: string, name: string, ending: string): string {
	const plain = name.replace(/\.\w+$/, '').normalize('NFKD').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 60) || 'image';
	for (let count = 1; ; count++) {
		const file = `${plain}${count === 1 ? '' : `-${count}`}.${ending}`;
		if (!paths.includes(`${folder}/${file}`)) return file;
	}
}

export async function addPicture(event: ApiEvent, id: string, chosen: File | string, from: string): Promise<{ src: string } | Refusal> {
	const picture = typeof chosen === 'string' ? await fromMedia(event, id, chosen) : { name: chosen.name, type: chosen.type, bytes: await chosen.arrayBuffer() };
	if (!picture) return { status: 404 };
	const ending = ENDINGS[picture.type];
	if (!ending) return { status: 415 };
	if (picture.bytes.byteLength > PICTURE_MAX) return { status: 413 };
	const project = await apiFetch(event, at(id));
	if (!project.ok) return { status: project.status };
	const paths = ((await project.json()) as ProjectDetail).files.map((file) => file.path);
	const { folder, address } = homeOf(paths, from);
	const name = freeName(paths, folder, picture.name, ending);
	const content = Buffer.from(picture.bytes).toString('base64');
	const saved = await apiFetch(event, `${at(id)}/files/${folder}/${name}`, { method: 'PUT', body: JSON.stringify({ content, encoding: 'base64' }) });
	return saved.ok ? { src: `${address}/${name}` } : { status: saved.status };
}
