import { m } from '$lib/paraglide/messages';

// Admin › Legal: the shapes the backend's /api/admin/legal answers (nomi_legal::documents) and
// what the forms send. Indonesian is the binding text and always required; English is optional,
// but whole (a title and a body) when given.

export type LegalText = { title: string; summary: string; body_md: string };

export type LegalVersion = {
	version: string;
	status: 'draft' | 'published';
	effective_at: string | null;
	material: boolean;
	published_at: string | null;
	updated_at: string;
	texts: { id: LegalText; en?: LegalText };
};

export type LegalDocument = { slug: string; sort: number; consent_key: string | null; deleted: boolean; versions: LegalVersion[] };

export type LegalListItem = {
	slug: string;
	sort: number;
	consent_key: string | null;
	deleted: boolean;
	title: string | null;
	current_version: string | null;
	draft_version: string | null;
	updated_at: string | null;
};

export type VersionInput = { version: string; effective_at: string | null; material: boolean; id: LegalText; en: LegalText | null };
export type DocumentInput = { slug: string; sort: number; consent_key: string | null };

type Read<T> = { ok: true; input: T } | { ok: false; message: string };

const VERSION = /^\d+(\.\d+)*$/;
const DATE = /^\d{4}-\d{2}-\d{2}$/;
const SLUG = /^[a-z0-9]+(-[a-z0-9]+)*$/;

const text = (form: FormData, name: string) => {
	const value = form.get(name);
	return typeof value === 'string' ? value : '';
};

/** A version's fields: `version`, `effective_at`, `material`, and `id_*` / `en_*` texts. */
export function versionFromForm(form: FormData): Read<VersionInput> {
	const version = text(form, 'version').trim();
	if (!VERSION.test(version)) return { ok: false, message: m.admin_legal_bad_version() };
	const effective = text(form, 'effective_at').trim();
	if (effective && !DATE.test(effective)) return { ok: false, message: m.admin_legal_bad_date() };
	const read = (lang: 'id' | 'en'): LegalText => ({ title: text(form, `${lang}_title`).trim(), summary: text(form, `${lang}_summary`).trim(), body_md: text(form, `${lang}_body`) });
	const id = read('id');
	if (!id.title || !id.body_md.trim()) return { ok: false, message: m.admin_legal_needs_id() };
	const en = read('en');
	const anyEnglish = Boolean(en.title || en.summary || en.body_md.trim());
	if (anyEnglish && (!en.title || !en.body_md.trim())) return { ok: false, message: m.admin_legal_half_english() };
	return { ok: true, input: { version, effective_at: effective || null, material: form.get('material') === 'on', id, en: anyEnglish ? en : null } };
}

/** A document's fields: `slug`, `sort`, `consent_key` (empty: people only read it). */
export function documentFromForm(form: FormData): Read<DocumentInput> {
	const slug = text(form, 'slug').trim();
	if (!SLUG.test(slug)) return { ok: false, message: m.admin_legal_bad_slug() };
	const sortText = text(form, 'sort').trim();
	if (sortText && !/^-?\d+$/.test(sortText)) return { ok: false, message: m.admin_legal_bad_order() };
	const consent = text(form, 'consent_key').trim();
	if (consent && !SLUG.test(consent)) return { ok: false, message: m.admin_legal_bad_slug() };
	return { ok: true, input: { slug, sort: sortText ? Number(sortText) : 0, consent_key: consent || null } };
}

/** The number a new version would take after `versions`: x.(y+1), or (x+1).0 for a material one. */
export function nextVersion(versions: string[], material: boolean): string {
	const parsed = versions.filter((v) => VERSION.test(v)).map((v) => v.split('.').map(Number));
	if (parsed.length === 0) return '1.0';
	parsed.sort((a, b) => a[0] - b[0] || (a[1] ?? 0) - (b[1] ?? 0));
	const [major, minor = 0] = parsed[parsed.length - 1];
	return material ? `${major + 1}.0` : `${major}.${minor + 1}`;
}
