import PDFDocument from 'pdfkit';
import { marked, type Token, type Tokens } from 'marked';
import { m } from '$lib/paraglide/messages';
import { legalDate } from '$lib/legal/dates';
import type { LegalLang } from '$lib/legal/links';
import type { LegalDoc } from './legal';

// A legal document's PDF ("Unduh PDF"), made on request from the version the backend has, so a
// document edited in Admin downloads as it now reads: A4, the header (LEGAL · VERSI x, the title,
// the summary, the dates, the binding-language notice), the text, and the operator at the end; the
// operator and the page on every page's foot. Pure JavaScript (pdfkit and its built-in Helvetica):
// the production image has no browser to print with.

const INK = '#1c1c1c';
const GREY = '#5c5c5c';
const FAINT = '#737373';
const RULE = '#d9d9d9';

const REGULAR = 'Helvetica';
const BOLD = 'Helvetica-Bold';
const ITALIC = 'Helvetica-Oblique';
const BOLD_ITALIC = 'Helvetica-BoldOblique';
const MONO = 'Courier';

const MARGIN = 56;
const BODY = 10.5;

type Run = { text: string; bold?: boolean; italic?: boolean; mono?: boolean; link?: string };
type Doc = PDFKit.PDFDocument;

/** The file a document's PDF is saved as. */
export const legalPdfName = (doc: Pick<LegalDoc, 'slug' | 'version' | 'lang'>) => `${doc.slug}-v${doc.version}-${doc.lang}.pdf`;

// Helvetica's built-in encoding is Windows-1252: what it can't draw is spelled out or replaced.
const CP1252 = new Set('€‚ƒ„…†‡ˆ‰Š‹ŒŽ‘’“”•–—˜™š›œžŸ');
const SPELLED: Record<string, string> = { '→': '->', '←': '<-', '≤': '<=', '≥': '>=', '≈': '~', '✓': 'v', '−': '-', ' ': ' ', ' ': ' ', ' ': ' ' };
const drawable = (text: string) => [...text].map((char) => (char.charCodeAt(0) <= 0xff || CP1252.has(char) ? char : (SPELLED[char] ?? '?'))).join('');

const ENTITIES: Record<string, string> = { '&amp;': '&', '&lt;': '<', '&gt;': '>', '&quot;': '"', '&#39;': "'" };
const decode = (text: string) => text.replace(/&(amp|lt|gt|quot|#39);/g, (entity) => ENTITIES[entity] ?? entity);

/** A block's inline Markdown as runs of one style each. */
function runsOf(tokens: Token[] | undefined, style: Omit<Run, 'text'> = {}): Run[] {
	return (tokens ?? []).flatMap((token): Run[] => {
		switch (token.type) {
			case 'strong':
				return runsOf((token as Tokens.Strong).tokens, { ...style, bold: true });
			case 'em':
				return runsOf((token as Tokens.Em).tokens, { ...style, italic: true });
			case 'del':
				return runsOf((token as Tokens.Del).tokens, style);
			case 'link':
				return runsOf((token as Tokens.Link).tokens, { ...style, link: (token as Tokens.Link).href });
			case 'codespan':
				return [{ ...style, text: decode((token as Tokens.Codespan).text), mono: true }];
			case 'br':
				return [{ ...style, text: '\n' }];
			case 'html':
				return [{ ...style, text: decode(token.raw.replace(/<[^>]*>/g, '')) }];
			default: {
				const nested = (token as { tokens?: Token[] }).tokens;
				if (nested?.length) return runsOf(nested, style);
				return [{ ...style, text: decode((token as { text?: string }).text ?? token.raw) }];
			}
		}
	});
}

const fontOf = (run: Run) => (run.mono ? MONO : run.bold && run.italic ? BOLD_ITALIC : run.bold ? BOLD : run.italic ? ITALIC : REGULAR);

class Writer {
	constructor(
		readonly pdf: Doc,
		readonly origin: string,
	) {}

	get left() {
		return this.pdf.page.margins.left;
	}
	get width() {
		return this.pdf.page.width - this.pdf.page.margins.left - this.pdf.page.margins.right;
	}

	/** Runs as one paragraph from `x`, `width` wide. */
	runs(runs: Run[], { size = BODY, color = INK, x = this.left, width = this.width, gap = 6 }: { size?: number; color?: string; x?: number; width?: number; gap?: number } = {}) {
		const shown = runs.filter((run) => run.text.length > 0);
		if (shown.length === 0) return;
		this.pdf.fontSize(size);
		shown.forEach((run, index) => {
			const last = index === shown.length - 1;
			const link = run.link ? new URL(run.link, this.origin).href : undefined;
			this.pdf.font(fontOf(run)).fillColor(link ? INK : color);
			const options = { continued: !last, link, underline: Boolean(link), lineGap: 2.5, paragraphGap: last ? gap : 0 };
			if (index === 0) this.pdf.text(drawable(run.text), x, this.pdf.y, { ...options, width });
			else this.pdf.text(drawable(run.text), options);
		});
		this.pdf.x = this.left;
	}

	plain(text: string, options: { size?: number; color?: string; font?: string; gap?: number; x?: number; width?: number } = {}) {
		this.pdf.font(options.font ?? REGULAR);
		this.runs([{ text, mono: options.font === MONO, bold: options.font === BOLD }], options);
	}

	rule(y = this.pdf.y) {
		this.pdf
			.moveTo(this.left, y)
			.lineTo(this.left + this.width, y)
			.lineWidth(0.5)
			.strokeColor(RULE)
			.stroke();
	}

	/** Room for `height` on this page, or the next one. */
	room(height: number) {
		if (this.pdf.y + height > this.pdf.page.height - this.pdf.page.margins.bottom) this.pdf.addPage();
	}

	blocks(tokens: Token[], indent = 0, color = INK) {
		for (const token of tokens) this.block(token, indent, color);
	}

	block(token: Token, indent: number, color: string) {
		const x = this.left + indent;
		const width = this.width - indent;
		switch (token.type) {
			case 'heading': {
				const heading = token as Tokens.Heading;
				this.room(60);
				this.pdf.moveDown(heading.depth <= 2 ? 0.8 : 0.5);
				this.runs(runsOf(heading.tokens, { bold: true }), { size: heading.depth <= 2 ? 14 : 11.5, x, width, gap: 5 });
				break;
			}
			case 'paragraph':
				this.runs(runsOf((token as Tokens.Paragraph).tokens), { x, width, color });
				break;
			case 'text':
				this.runs(runsOf((token as Tokens.Text).tokens ?? [token]), { x, width, color });
				break;
			case 'list':
				this.list(token as Tokens.List, indent, color);
				break;
			case 'blockquote':
				this.blocks((token as Tokens.Blockquote).tokens, indent + 10, GREY);
				break;
			case 'code':
				this.plain((token as Tokens.Code).text, { font: MONO, size: 9, x, width, color: GREY });
				break;
			case 'table':
				this.table(token as Tokens.Table);
				break;
			case 'hr':
				this.pdf.moveDown(0.4);
				this.rule();
				this.pdf.moveDown(0.6);
				break;
			case 'html':
				this.plain(decode(token.raw.replace(/<[^>]*>/g, '').trim()), { x, width, color });
				break;
			default:
				break;
		}
	}

	list(list: Tokens.List, indent: number, color: string) {
		const start = typeof list.start === 'number' ? list.start : 1;
		list.items.forEach((item, index) => {
			this.room(30);
			const marker = list.ordered ? `${start + index}.` : '•';
			const y = this.pdf.y;
			this.pdf.font(REGULAR).fontSize(BODY).fillColor(color).text(marker, this.left + indent, y, { width: 16, lineBreak: false });
			this.pdf.y = y;
			this.blocks(item.tokens, indent + 16, color);
		});
		this.pdf.x = this.left;
	}

	/** A table as one block per row: its first cell, then each other cell with its column's name (as a phone shows it). */
	table(table: Tokens.Table) {
		this.pdf.moveDown(0.2);
		this.rule();
		this.pdf.moveDown(0.5);
		for (const row of table.rows) {
			this.room(50);
			row.forEach((cell, index) => {
				if (index === 0) this.runs(runsOf(cell.tokens, { bold: true }), { size: 9.5, gap: 2 });
				else this.runs([{ text: `${drawable(table.header[index]?.text ?? '')}: `, bold: false }, ...runsOf(cell.tokens)], { size: 9.5, color: INK, gap: 2 });
			});
			this.pdf.moveDown(0.4);
			this.rule();
			this.pdf.moveDown(0.5);
		}
	}
}

/** The document's PDF, as bytes. `origin` makes its links to other pages whole addresses. */
export function renderLegalPdf(doc: LegalDoc, origin = 'https://nomi.build'): Promise<Uint8Array> {
	const locale = { locale: doc.lang as LegalLang };
	const pdf = new PDFDocument({
		size: 'A4',
		margins: { top: MARGIN, bottom: 64, left: MARGIN, right: MARGIN },
		bufferPages: true,
		lang: doc.lang,
		info: { Title: drawable(doc.title), Subject: drawable(doc.summary), Author: drawable(m.legal_operator_name({}, locale)) },
	});
	const chunks: Buffer[] = [];
	pdf.on('data', (chunk: Buffer) => chunks.push(chunk));
	const done = new Promise<Uint8Array>((resolve, reject) => {
		pdf.on('end', () => resolve(new Uint8Array(Buffer.concat(chunks))));
		pdf.on('error', reject);
	});
	const write = new Writer(pdf, origin);

	// The header.
	write.plain(m.legal_eyebrow_version({ version: doc.version }, locale).toUpperCase(), { font: MONO, size: 8, color: FAINT, gap: 8 });
	write.plain(doc.title, { font: BOLD, size: 22, gap: 6 });
	if (doc.summary) write.plain(doc.summary, { size: 11, color: GREY, gap: 6 });
	const effective = legalDate(doc.effectiveAt, doc.lang);
	const updated = legalDate(doc.publishedAt, doc.lang);
	const dates = [effective && m.legal_effective({ date: effective }, locale), updated && m.legal_updated({ date: updated }, locale)].filter(Boolean).join(' · ');
	if (dates) write.plain(dates, { size: 9, color: FAINT, gap: 6 });
	write.plain(m.legal_binding_notice({}, locale), { size: 9, color: GREY, gap: 10 });
	write.rule();
	pdf.moveDown(0.8);

	// The text.
	write.blocks(marked.lexer(doc.body, { gfm: true }));

	// The operator, kept whole at the end.
	write.room(130);
	pdf.moveDown(1);
	write.rule();
	pdf.moveDown(0.6);
	write.plain(m.legal_operator({}, locale).toUpperCase(), { font: MONO, size: 8, color: FAINT, gap: 6 });
	for (const [label, value] of [
		[m.legal_operator_company({}, locale), m.legal_operator_name({}, locale)],
		[m.legal_operator_nib({}, locale), m.legal_operator_nib_value({}, locale)],
		[m.legal_operator_address({}, locale), m.legal_operator_address_value({}, locale)],
		[m.legal_operator_contact({}, locale), m.legal_operator_contact_value({}, locale)],
	]) {
		const y = pdf.y;
		pdf.font(REGULAR).fontSize(9.5).fillColor(FAINT).text(drawable(label), write.left, y, { width: 110 });
		const labelBottom = pdf.y;
		pdf.font(REGULAR).fontSize(9.5).fillColor(INK).text(drawable(value), write.left + 120, y, { width: write.width - 120 });
		pdf.y = Math.max(pdf.y, labelBottom) + 4;
	}

	// Every page's foot: who and where, and the page.
	const range = pdf.bufferedPageRange();
	const foot = drawable(`${m.legal_operator_name({}, locale)} · ${new URL(`/legal/${doc.slug}`, origin).host}/legal/${doc.slug} · v${doc.version}`);
	for (let index = range.start; index < range.start + range.count; index++) {
		pdf.switchToPage(index);
		const bottom = pdf.page.margins.bottom;
		pdf.page.margins.bottom = 0;
		const y = pdf.page.height - 40;
		pdf.font(REGULAR).fontSize(7.5).fillColor(FAINT);
		pdf.text(foot, MARGIN, y, { width: pdf.page.width - MARGIN * 2 - 60, lineBreak: false });
		pdf.text(`${index + 1} / ${range.count}`, pdf.page.width - MARGIN - 60, y, { width: 60, align: 'right', lineBreak: false });
		pdf.page.margins.bottom = bottom;
	}
	pdf.end();
	return done;
}
