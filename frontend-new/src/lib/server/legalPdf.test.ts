import { inflateSync } from 'node:zlib';
import { describe, expect, it } from 'vitest';
import { legalPdfName, renderLegalPdf } from './legalPdf';

const doc = {
	slug: 'privasi',
	lang: 'id' as const,
	version: '1.1',
	title: 'Kebijakan Privasi',
	summary: 'Menjelaskan data pribadi apa yang diproses Nomi.',
	body: '> Templat.\n\n## Ringkasan\n\n- Chat **tidak** dipakai melatih model → aman.\n- Lihat [Ketentuan](/legal/ketentuan).\n\n| Kategori | Contoh |\n|---|---|\n| Akun | email |\n\n1. satu\n2. dua\n\n---\n\nSelesai.',
	effectiveAt: '2027-02-01T00:00:00Z',
	publishedAt: '2027-01-15T00:00:00Z',
	history: [],
};

/** Every text a PDF draws, from its (deflated) page streams: hex and literal strings decoded. */
function drawnText(pdf: Uint8Array): string {
	const raw = Buffer.from(pdf).toString('latin1');
	const streams = [...raw.matchAll(/stream\r?\n([\s\S]*?)\r?\nendstream/g)].map((match) => {
		try {
			return inflateSync(Buffer.from(match[1], 'latin1')).toString('latin1');
		} catch {
			return match[1];
		}
	});
	const hex = (part: string) => [...part.matchAll(/<([0-9a-fA-F]*)>/g)].map((match) => Buffer.from(match[1], 'hex').toString('latin1')).join('');
	const literal = (part: string) => part.replace(/\\([()\\])/g, '$1');
	return streams
		.join('\n')
		.replace(/\[([^\]]*)\]\s*TJ/g, (_, parts: string) => ` ${hex(parts)} `)
		.replace(/<([0-9a-fA-F]+)>\s*Tj/g, (_, h: string) => ` ${Buffer.from(h, 'hex').toString('latin1')} `)
		.replace(/\(((?:\\.|[^\\)])*)\)\s*Tj/g, (_, s: string) => ` ${literal(s)} `)
		.replace(/\s+/g, ' ');
}

describe('a legal document as a PDF', () => {
	it('is a PDF named for the document, with its title, version, dates and text', async () => {
		const pdf = await renderLegalPdf(doc);
		expect(Buffer.from(pdf).subarray(0, 5).toString()).toBe('%PDF-');
		const text = drawnText(pdf);
		for (const expected of ['Kebijakan Privasi', 'VERSI 1.1', 'Berlaku 1 Februari 2027', 'Ringkasan', 'Akun', 'Contoh:', 'email', 'PENYELENGGARA', 'PT Gak Kemahalan Gak Kemurahan']) {
			expect(text).toContain(expected);
		}
		expect(Buffer.from(pdf).toString('latin1')).toContain('/Title ');
	});

	it('is in English for an English reader', async () => {
		const text = drawnText(await renderLegalPdf({ ...doc, lang: 'en', title: 'Privacy Policy' }));
		expect(text).toContain('VERSION 1.1');
		expect(text).toContain('OPERATOR');
	});

	it('is saved under the document, version and language', () => {
		expect(legalPdfName({ slug: 'privasi', version: '1.1', lang: 'en' })).toBe('privasi-v1.1-en.pdf');
	});
});
