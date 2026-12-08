import { browser } from '$app/environment';
import { invalidateAll } from '$app/navigation';
import type { Idea, IssueStatus, IssueType, Item, Post, Project, ProjectMilestone, Team } from '$lib/domain/types';

const SIDEBAR_KEY = 'nomi-portal-sidebar';
const DENSITY_KEY = 'nomi-portal-density';

export const ui = $state({
	peek: null as null | { post: Post | null; preset: Partial<Post> },
	idea: null as Idea | null,
	item: null as null | { item: Item | null },
	issueId: null as number | null,
	newIssue: null as null | {
		projectId?: number;
		status?: IssueStatus;
		type?: IssueType;
		parentId?: number | null;
		sprintId?: number | null;
		dueDate?: string;
	},
	newProject: false,
	editProject: null as Project | null,
	teamModal: null as null | { team: Team | null },
	milestone: null as null | { projectId: number; milestone: ProjectMilestone | null; dueDate?: string },
	palette: false,
	shortcuts: false,
	sidebarCollapsed: false,
	density: 'comfortable' as 'comfortable' | 'compact',
	toast: '' as string,
	navOpen: false,
	agent: false,
});

export function initPortalPrefs() {
	if (!browser) return;
	try {
		ui.sidebarCollapsed = localStorage.getItem(SIDEBAR_KEY) === 'collapsed';
		const d = localStorage.getItem(DENSITY_KEY);
		if (d === 'compact' || d === 'comfortable') ui.density = d;
	} catch {}
}

export function toggleSidebar() {
	ui.sidebarCollapsed = !ui.sidebarCollapsed;
	if (!browser) return;
	try {
		localStorage.setItem(SIDEBAR_KEY, ui.sidebarCollapsed ? 'collapsed' : 'expanded');
	} catch {}
}

export function setDensity(next: 'comfortable' | 'compact') {
	ui.density = next;
	if (!browser) return;
	try {
		localStorage.setItem(DENSITY_KEY, next);
	} catch {}
}

let toastTimer: ReturnType<typeof setTimeout> | undefined;
export function toast(msg: string) {
	ui.toast = msg;
	clearTimeout(toastTimer);
	toastTimer = setTimeout(() => (ui.toast = ''), 2600);
}

export const openPost = (post: Post | null, preset: Partial<Post> = {}) => (ui.peek = { post, preset });
export const openIssue = (issueId: number) => (ui.issueId = issueId);
export const openNewIssue = (preset: NonNullable<typeof ui.newIssue> = {}) => (ui.newIssue = preset);

export class FieldErrors extends Error {
	constructor(public errors: Record<string, string>) {
		super('Check the highlighted fields.');
	}
}

export async function api<T = unknown>(method: 'POST' | 'PUT' | 'PATCH' | 'DELETE', url: string, data?: unknown, done?: string): Promise<T> {
	let res: Response;
	try {
		res = await fetch(url, {
			method,
			headers: data === undefined ? {} : { 'content-type': 'application/json' },
			body: data === undefined ? undefined : JSON.stringify(data),
		});
	} catch {
		toast('You seem to be offline. Nothing was saved.');
		throw new Error('offline');
	}
	if (res.status === 401) {
		location.href = '/login?next=' + encodeURIComponent(location.pathname);
		throw new Error('signed out');
	}
	const json = await res.json().catch(() => ({}));
	if (res.status === 422) throw new FieldErrors(json.errors ?? {});
	if (!res.ok) {
		toast(json.message ?? 'Couldn’t save. Try again.');
		throw new Error(json.message ?? 'failed');
	}
	await invalidateAll();
	if (done) toast(done);
	return json as T;
}

export async function apiFormData<T = unknown>(url: string, form: FormData, done?: string): Promise<T> {
	let res: Response;
	try {
		res = await fetch(url, { method: 'POST', body: form });
	} catch {
		toast('You seem to be offline. Upload failed.');
		throw new Error('offline');
	}
	if (res.status === 401) {
		location.href = '/login?next=' + encodeURIComponent(location.pathname);
		throw new Error('signed out');
	}
	const json = await res.json().catch(() => ({}));
	if (res.status === 422) throw new FieldErrors(json.errors ?? {});
	if (!res.ok) {
		toast(json.message ?? 'Upload failed. Try again.');
		throw new Error(json.message ?? 'failed');
	}
	await invalidateAll();
	if (done) toast(done);
	return json as T;
}
