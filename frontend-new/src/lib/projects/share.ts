export type TryLink = { id: string; url: string; created_at: string; expires_at: string };
export type ClosedBy = 'reports' | 'staff';
export type Sharing = { available: boolean; shares: TryLink[]; closed_by: ClosedBy | null };
export type NoLink = 'closed_by_staff' | 'not_available' | 'failed';
export type MadeLink = { link: TryLink } | { refused: NoLink };

const at = (project: string) => `/projects/${project}/preview-shares`;

export async function loadSharing(project: string): Promise<Sharing | null> {
	const response = await fetch(at(project)).catch(() => null);
	return response?.ok ? ((await response.json()) as Sharing) : null;
}

export async function makeLink(project: string): Promise<MadeLink> {
	const response = await fetch(at(project), { method: 'POST' }).catch(() => null);
	const body = (await response?.json().catch(() => null)) as (TryLink & { error?: string }) | null;
	if (response?.ok && body) return { link: body };
	return { refused: body?.error === 'closed_by_staff' || body?.error === 'not_available' ? body.error : 'failed' };
}

export async function closeLink(project: string, share: string): Promise<boolean> {
	const response = await fetch(`${at(project)}/${share}`, { method: 'DELETE' }).catch(() => null);
	return response?.ok === true || response?.status === 404;
}
