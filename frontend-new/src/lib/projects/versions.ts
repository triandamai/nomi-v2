import type { Restored } from '$lib/chat/build/undo';
import { m } from '$lib/paraglide/messages';

export type AppVersion = {
	version: number;
	by: { name: string | null; agent: string | null };
	at: string;
	summary: string | null;
	files: number;
	restorable: boolean;
	restored_from: number | null;
	current: boolean;
};

export type VersionList = { versions: AppVersion[]; current: number; has_more: boolean };

export async function goBackTo(project: string, version: number): Promise<Restored> {
	const response = await fetch(`/projects/${encodeURIComponent(project)}/versions/${version}/restore`, { method: 'POST' }).catch(() => null);
	if (response?.ok) return 'done';
	const why = ((await response?.json().catch(() => null)) as { error?: string } | null | undefined)?.error;
	return why === 'building' || why === 'no_files' ? why : 'failed';
}

export async function loadVersions(project: string, before?: number): Promise<VersionList | null> {
	const response = await fetch(`/projects/${encodeURIComponent(project)}/versions${before === undefined ? '' : `?before=${before}`}`).catch(() => null);
	return response?.ok ? ((await response.json().catch(() => null)) as VersionList | null) : null;
}

export function versionTitle({ restored_from, by, summary }: AppVersion): string {
	if (restored_from !== null) return m.versions_went_back({ version: String(restored_from) });
	if (by.agent) return summary?.trim() || by.agent;
	return by.name ? m.versions_by_hand({ name: by.name }) : m.versions_start();
}
