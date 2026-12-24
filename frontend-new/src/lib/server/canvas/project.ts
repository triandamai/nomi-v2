import { createHash } from 'node:crypto';
import type { ProjectDetail } from '$lib/adapters/api';
import type { Edit, Look, Refused, SaveAnswer } from '$lib/canvas/edits';
import type { Theme } from '$lib/canvas/theme';
import { apiFetch, type ApiEvent } from '$lib/server/api';
import { changeFiles, type Changed } from './apply';
import { type Asked, lookAt } from './look';
import type { ReadFile } from './locate';
import { findTheme } from './theme';

export const EDITS_MAX = 200;
const FILES_AT_ONCE = 20;
const TRIES = 3;

export type Failed = { failed: true; status: number; message: string };
type FileRead = { text: string; fingerprint: string } | null;

const at = (id: string) => `/api/projects/${encodeURIComponent(id)}`;

class ProjectFiles {
	private kept = new Map<string, Promise<FileRead>>();

	constructor(
		private readonly event: ApiEvent,
		private readonly id: string,
	) {}

	private open(path: string): Promise<FileRead> {
		const known = this.kept.get(path);
		if (known) return known;
		const opened = this.load(path);
		this.kept.set(path, opened);
		return opened;
	}

	private async load(path: string): Promise<FileRead> {
		const response = await apiFetch(this.event, `${at(this.id)}/files/${path.split('/').map(encodeURIComponent).join('/')}`);
		if (!response.ok) return null;
		const bytes = new Uint8Array(await response.arrayBuffer());
		try {
			return { text: new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(bytes), fingerprint: createHash('sha256').update(bytes).digest('hex') };
		} catch {
			return null;
		}
	}

	read: ReadFile = async (path) => (await this.open(path))?.text ?? null;

	fingerprint = async (path: string): Promise<string | null> => (await this.open(path))?.fingerprint ?? null;
}

async function pathsOf(event: ApiEvent, id: string): Promise<string[]> {
	const response = await apiFetch(event, at(id));
	return response.ok ? ((await response.json()) as ProjectDetail).files.map((file) => file.path) : [];
}

async function themeIn(paths: string[], read: ReadFile): Promise<Theme | null> {
	const theme = await findTheme(paths, read);
	if (!theme || theme.classes.length > 0) return theme;
	const config = paths.find((path) => /^tailwind\.config\.\w+$/.test(path));
	const [settings, installed] = await Promise.all([config ? read(config) : null, read('package.json')]);
	const names = theme.colours.map((colour) => colour.name);
	const isSetUp = (name: string) => settings?.includes(`var(--${name})`) ?? false;
	return { ...theme, classes: settings === null && /tailwindcss/.test(installed ?? '') ? [] : settings === null ? names : names.filter(isSetUp) };
}

export async function themeOf(event: ApiEvent, id: string): Promise<Theme | null> {
	return themeIn(await pathsOf(event, id), new ProjectFiles(event, id).read);
}

export const lookOf = (event: ApiEvent, id: string, asked: Asked): Promise<Look> => lookAt(asked, new ProjectFiles(event, id).read);

const usesTheme = (edit: Edit) => edit.change.kind === 'style' && [edit.change.set.color, edit.change.set.background].some((value) => value && !value.startsWith('#'));

async function send(event: ApiEvent, id: string, page: string, { files }: Changed, from: ProjectFiles): Promise<Response> {
	const changed = await Promise.all([...files].map(async ([path, { content, what }]) => ({ path, content, expected: await from.fingerprint(path), what })));
	return apiFetch(event, `${at(id)}/edits`, { method: 'POST', body: JSON.stringify({ page, files: changed }) });
}

export async function saveEdits(event: ApiEvent, id: string, page: string, edits: Edit[], refused: Refused[]): Promise<SaveAnswer | Failed> {
	const paths = edits.some(usesTheme) ? await pathsOf(event, id) : [];
	for (let attempt = 0; attempt < TRIES; attempt++) {
		const from = new ProjectFiles(event, id);
		const colours = paths.length > 0 ? ((await themeIn(paths, from.read))?.classes ?? []) : [];
		const changed = await changeFiles(edits, from.read, colours);
		const answer = { saved: changed.saved, refused: [...refused, ...changed.refused] };
		if (changed.files.size === 0) return { version: null, before: null, ...answer };
		if (changed.files.size > FILES_AT_ONCE) return { failed: true, status: 413, message: '' };
		const response = await send(event, id, page, changed, from);
		if (response.ok) {
			const { version, before } = (await response.json()) as { version: number; before: number };
			return { version, before, ...answer };
		}
		if (response.status !== 409) return { failed: true, status: response.status, message: '' };
	}
	return { version: null, before: null, saved: [], refused: [...refused, ...edits.map(({ id: edit }) => ({ id: edit, why: 'changed' as const }))] };
}
