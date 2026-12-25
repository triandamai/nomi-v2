import { isRedirect } from '@sveltejs/kit';
import type { OrgDetail, OrgInvite, OrgList, OrgRole, OrgSummary } from '$lib/adapters/api';
import { apiFetch, type ApiEvent } from './api';

// Settings › Workspace's calls to the backend, as the person: the workspace with its members (and,
// for owners and admins, its open invites), renaming it, inviting an address, taking an invite
// back, changing someone's role, and removing someone or leaving. The backend's reasons are plain
// words ("they're already a member"), passed on as they are.

export type Sent<T> = { ok: true; data: T } | { ok: false; status: number; message: string };

async function call(event: ApiEvent, path: string, init?: RequestInit): Promise<Response> {
	try {
		return await apiFetch(event, path, init);
	} catch (error) {
		if (isRedirect(error)) throw error;
		return new Response('', { status: 503 });
	}
}

async function send<T>(event: ApiEvent, path: string, method: string, body?: unknown): Promise<Sent<T>> {
	const response = await call(event, path, { method, ...(body !== undefined && { body: JSON.stringify(body) }) });
	const text = await response.text();
	if (!response.ok) return { ok: false, status: response.status, message: text.trim().slice(0, 200) };
	return { ok: true, data: (text ? JSON.parse(text) : null) as T };
}

export type WorkspaceData = { detail: OrgDetail; summary: OrgSummary | null; projectsHere: boolean } | { detail: null; status: number };

export async function loadWorkspace(event: ApiEvent, id: string): Promise<WorkspaceData> {
	const at = `/api/orgs/${encodeURIComponent(id)}`;
	const [detail, list] = await Promise.all([call(event, at), call(event, '/api/orgs')]);
	if (!detail.ok) return { detail: null, status: detail.status };
	const orgs = list.ok ? ((await list.json()) as OrgList) : null;
	return { detail: (await detail.json()) as OrgDetail, summary: orgs?.orgs.find((org) => org.id === id) ?? null, projectsHere: orgs?.project_org_id === id };
}

const org = (id: string) => `/api/orgs/${encodeURIComponent(id)}`;

export const rename = (event: ApiEvent, id: string, name: string) => send<unknown>(event, org(id), 'PATCH', { name });
export const invite = (event: ApiEvent, id: string, email: string, role: Exclude<OrgRole, 'owner'>) =>
	send<OrgInvite>(event, `${org(id)}/invites`, 'POST', { email, role });
export const revoke = (event: ApiEvent, id: string, code: string) => send<void>(event, `${org(id)}/invites/${encodeURIComponent(code)}`, 'DELETE');
export const setRole = (event: ApiEvent, id: string, userId: string, role: OrgRole) => send<void>(event, `${org(id)}/members/${encodeURIComponent(userId)}`, 'PATCH', { role });
/** Removes someone, or leaves when it's the person themselves. */
export const removeMember = (event: ApiEvent, id: string, userId: string) => send<void>(event, `${org(id)}/members/${encodeURIComponent(userId)}`, 'DELETE');

export const closeWorkspace = (event: ApiEvent, id: string) => send<void>(event, org(id), 'DELETE');

export type KbSourceType = 'markdown' | 'llms_txt' | 'url' | 'kb_articles';
export type GenUiSourceType = 'markdown' | 'llms_txt' | 'url';

export type OrgSupportKey = {
	id: string;
	org_id: string;
	name: string;
	prefix: string;
	product_name: string;
	parent_session_id: string | null;
	gen_ui_enabled: boolean;
	gen_ui_source_type: GenUiSourceType;
	gen_ui_catalog: string;
	gen_ui_url: string;
	kb_source_type: KbSourceType;
	kb_markdown: string;
	kb_url: string;
	webhook_url: string;
	webhook_secret: string;
	created_by: string | null;
	created_at: string;
	last_used_at: string | null;
	revoked_at: string | null;
};

export type OrgSupportKeysResponse = {
	enabled: boolean;
	can_manage: boolean;
	keys: OrgSupportKey[];
};

export type CreateOrgSupportKeyInput = {
	name: string;
	product_name: string;
	gen_ui_enabled: boolean;
	gen_ui_source_type: GenUiSourceType;
	gen_ui_catalog: string;
	gen_ui_url: string;
	kb_source_type: KbSourceType;
	kb_markdown: string;
	kb_url: string;
	webhook_url: string;
};

export type CreatedOrgSupportKey = OrgSupportKey & {
	secret: string;
};

export type UpdateOrgSupportKeyInput = Partial<CreateOrgSupportKeyInput> & {
	rotate_webhook_secret?: boolean;
};

export async function loadSupportKeys(event: ApiEvent, id: string): Promise<OrgSupportKeysResponse | null> {
	const res = await call(event, `${org(id)}/support/keys`);
	if (!res.ok) return null;
	return (await res.json()) as OrgSupportKeysResponse;
}

export const createSupportKey = (event: ApiEvent, id: string, input: CreateOrgSupportKeyInput) =>
	send<CreatedOrgSupportKey>(event, `${org(id)}/support/keys`, 'POST', input);

export const updateSupportKey = (event: ApiEvent, id: string, keyId: string, input: UpdateOrgSupportKeyInput) =>
	send<OrgSupportKey>(event, `${org(id)}/support/keys/${encodeURIComponent(keyId)}`, 'PATCH', input);

export const revokeSupportKey = (event: ApiEvent, id: string, keyId: string) =>
	send<void>(event, `${org(id)}/support/keys/${encodeURIComponent(keyId)}`, 'DELETE');

export type BrandKitPaletteSet = {
	bg: string;
	surface: string;
	ink: string;
	muted: string;
	accent: string;
	border: string;
};

export type BrandKitPalette = BrandKitPaletteSet & {
	dark?: BrandKitPaletteSet | null;
};

export type BrandKitTypography = {
	heading: string;
	body: string;
	mono?: string | null;
};

export type BrandKit = {
	id: string;
	org_id: string;
	name: string;
	is_default: boolean;
	logo_url: string | null;
	palette: BrandKitPalette;
	typography: BrandKitTypography;
	radii_px: number | null;
	tone_notes: string;
	dos_and_donts: string;
	source_url: string | null;
	created_by: string | null;
	created_at: string;
	updated_at: string;
};

export type BrandKitListResponse = {
	brand_kits: BrandKit[];
};

export async function loadBrandKits(event: ApiEvent, orgId: string): Promise<{ ok: true; kits: BrandKit[] } | { ok: false; status: number; kits: BrandKit[] }> {
	const res = await call(event, `${org(orgId)}/brand-kits`);
	if (!res.ok) return { ok: false, status: res.status, kits: [] };
	const data = (await res.json().catch(() => ({ brand_kits: [] }))) as Partial<BrandKitListResponse>;
	return { ok: true, kits: Array.isArray(data.brand_kits) ? data.brand_kits : [] };
}

