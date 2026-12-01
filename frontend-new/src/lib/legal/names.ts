import type { Component } from 'svelte';
import { Ban, Bot, Building2, Cookie, FileText, Flag, Network, Receipt, Shield, type LucideProps } from '@lucide/svelte';
import { m } from '$lib/paraglide/messages';
import type { LegalLang } from './links';

// Each document's glyph (the hub, the phone lists), and for the documents Nomi starts with a short
// name and what it covers in the app's own words (Settings › Terms & privacy, the consent gate):
// what the backend says (titles and summaries edited in Admin) comes first wherever it's loaded. A
// document added later wears the file glyph. The AI statement wears `bot`: the pen's sparkles are
// banned in Nomi's UI (AGENTS.md §9).

export type LegalName = { title: string; about: string; icon: Component<LucideProps> };

export function legalName(slug: string, lang: LegalLang): LegalName | undefined {
	const locale = { locale: lang };
	switch (slug) {
		case 'privasi':
			return { title: m.legal_doc_privasi({}, locale), about: m.legal_doc_privasi_about({}, locale), icon: Shield };
		case 'ketentuan':
			return { title: m.legal_doc_ketentuan({}, locale), about: m.legal_doc_ketentuan_about({}, locale), icon: FileText };
		case 'penggunaan':
			return { title: m.legal_doc_penggunaan({}, locale), about: m.legal_doc_penggunaan_about({}, locale), icon: Ban };
		case 'pembayaran':
			return { title: m.legal_doc_pembayaran({}, locale), about: m.legal_doc_pembayaran_about({}, locale), icon: Receipt };
		case 'cookie':
			return { title: m.legal_doc_cookie({}, locale), about: m.legal_doc_cookie_about({}, locale), icon: Cookie };
		case 'ai':
			return { title: m.legal_doc_ai({}, locale), about: m.legal_doc_ai_about({}, locale), icon: Bot };
		case 'sub-pemroses':
			return { title: m.legal_doc_subprocessors({}, locale), about: m.legal_doc_subprocessors_about({}, locale), icon: Network };
		case 'laporan':
			return { title: m.legal_doc_laporan({}, locale), about: m.legal_doc_laporan_about({}, locale), icon: Flag };
		case 'penyelenggara':
			return { title: m.legal_doc_penyelenggara({}, locale), about: m.legal_doc_penyelenggara_about({}, locale), icon: Building2 };
		default:
			return undefined;
	}
}

/** A document's glyph: its own, or the file glyph for one added later. */
export const legalIcon = (slug: string): Component<LucideProps> => legalName(slug, 'id')?.icon ?? FileText;
