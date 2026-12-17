import { PDFDocument, PDFName, PDFString, StandardFonts, rgb, type PDFFont, type PDFPage } from 'pdf-lib';
import { marked, type Token, type Tokens } from 'marked';
import { m } from '$lib/paraglide/messages';
import { legalDate } from '$lib/legal/dates';
import type { LegalLang } from '$lib/legal/links';
import type { LegalDoc } from './legal';

const A4_WIDTH = 595.28;
const A4_HEIGHT = 841.89;
const MARGIN = 56;
const BOTTOM_MARGIN = 64;
const BODY = 10.5;
const LINE_GAP = 2.5;

const INK = rgb(0x1c / 255, 0x1c / 255, 0x1c / 255);
const GREY = rgb(0x5c / 255, 0x5c / 255, 0x5c / 255);
const FAINT = rgb(0x73 / 255, 0x73 / 255, 0x73 / 255);
const RULE = rgb(0xd9 / 255, 0xd9 / 255, 0xd9 / 255);

type Color = ReturnType<typeof rgb>;
type FontKind = 'regular' | 'bold' | 'italic' | 'boldItalic' | 'mono';
type Fonts = Record<FontKind, PDFFont>;
type Run = { text: string; bold?: boolean; italic?: boolean; mono?: boolean; link?: string };

export const legalPdfName = (doc: Pick<LegalDoc, 'slug' | 'version' | 'lang'>) => `${doc.slug}-v${doc.version}-${doc.lang}.pdf`;

const CP1252 = new Set('€‚ƒ„…†‡ˆ‰Š‹ŒŽ‘’“”•–—˜™š›œžŸ');
const SPELLED: Record<string, string> = { '→': '->', '←': '<-', '≤': '<=', '≥': '>=', '≈': '~', '✓': 'v', '−': '-', '\u00a0': ' ', '\u2009': ' ', '\u202f': ' ' };
const drawable = (text: string) => [...text].map((char) => (char.charCodeAt(0) <= 0xff || CP1252.has(char) ? char : (SPELLED[char] ?? '?'))).join('');

const ENTITIES: Record<string, string> = { '&amp;': '&', '&lt;': '<', '&gt;': '>', '&quot;': '"', '&#39;': "'" };
const decode = (text: string) => text.replace(/&(amp|lt|gt|quot|#39);/g, (entity) => ENTITIES[entity] ?? entity);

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

const fontKeyOf = (run: Run): FontKind => (run.mono ? 'mono' : run.bold && run.italic ? 'boldItalic' : run.bold ? 'bold' : run.italic ? 'italic' : 'regular');

type StyledWord = { text: string; font: PDFFont; color: Color; link?: string; newline?: boolean };

class Writer {
	page: PDFPage;
	y: number;

	constructor(
		readonly pdf: PDFDocument,
		readonly fonts: Fonts,
		readonly origin: string,
	) {
		this.page = pdf.addPage([A4_WIDTH, A4_HEIGHT]);
		this.y = A4_HEIGHT - MARGIN;
	}

	get left() {
		return MARGIN;
	}

	get width() {
		return A4_WIDTH - MARGIN * 2;
	}

	addPage() {
		this.page = this.pdf.addPage([A4_WIDTH, A4_HEIGHT]);
		this.y = A4_HEIGHT - MARGIN;
	}

	room(height: number) {
		if (this.y - height < BOTTOM_MARGIN) this.addPage();
	}

	moveDown(lines: number, size = BODY) {
		this.y -= lines * (size * 1.25 + LINE_GAP);
		if (this.y < BOTTOM_MARGIN) this.addPage();
	}

	rule(y = this.y) {
		this.page.drawLine({
			start: { x: this.left, y },
			end: { x: this.left + this.width, y },
			thickness: 0.5,
			color: RULE,
		});
	}

	private addLinkAnnotation(x: number, y: number, width: number, height: number, href: string) {
		const link = this.pdf.context.register(
			this.pdf.context.obj({
				Type: 'Annot',
				Subtype: 'Link',
				Rect: [x, y - 2, x + width, y + height],
				Border: [0, 0, 0],
				A: { Type: 'Action', S: 'URI', URI: PDFString.of(href) },
			}),
		);
		const existing = this.page.node.Annots();
		if (existing) existing.push(link);
		else this.page.node.set(PDFName.of('Annots'), this.pdf.context.obj([link]));
	}

	runs(
		runs: Run[],
		{ size = BODY, color = INK, x = this.left, width = this.width, gap = 6 }: { size?: number; color?: Color; x?: number; width?: number; gap?: number } = {},
	) {
		const shown = runs.filter((run) => run.text.length > 0);
		if (shown.length === 0) return;

		const lineHeight = size * 1.25 + LINE_GAP;
		const pieces: StyledWord[] = [];

		for (const run of shown) {
			const font = this.fonts[fontKeyOf(run)];
			const link = run.link ? new URL(run.link, this.origin).href : undefined;
			const runColor = link ? INK : color;
			const clean = drawable(run.text);
			const lines = clean.split('\n');
			lines.forEach((segment, lineIndex) => {
				if (lineIndex > 0) pieces.push({ text: '', font, color: runColor, newline: true });
				const tokens = segment.match(/\S+|\s+/g) ?? [];
				for (const token of tokens) {
					pieces.push({ text: token, font, color: runColor, link });
				}
			});
		}

		let cursorX = x;
		const maxX = x + width;
		let lineHasContent = false;
		/** @type {Array<{ text: string; x: number; w: number; font: PDFFont; color: Color; link?: string }>} */
		let lineSpans: { text: string; x: number; w: number; font: PDFFont; color: Color; link?: string }[] = [];

		const flushLine = () => {
			if (lineSpans.length === 0) return;
			const drawY = this.y - size;
			// Merge adjacent spans sharing font, color, and link into single drawText calls.
			let current = { ...lineSpans[0] };
			const merged: typeof lineSpans = [];
			for (let i = 1; i < lineSpans.length; i++) {
				const next = lineSpans[i];
				if (next.font === current.font && next.color === current.color && next.link === current.link) {
					current.text += next.text;
					current.w += next.w;
				} else {
					merged.push(current);
					current = { ...next };
				}
			}
			merged.push(current);

			for (const span of merged) {
				const trimmedEnd = span.text.replace(/\s+$/, '');
				if (!trimmedEnd) continue;
				const drawWidth = span.font.widthOfTextAtSize(trimmedEnd, size);
				this.page.drawText(trimmedEnd, { x: span.x, y: drawY, size, font: span.font, color: span.color });
				if (span.link) {
					this.page.drawLine({ start: { x: span.x, y: drawY - 1.5 }, end: { x: span.x + drawWidth, y: drawY - 1.5 }, thickness: 0.5, color: span.color });
					this.addLinkAnnotation(span.x, drawY, drawWidth, size, span.link);
				}
			}
			lineSpans = [];
		};

		const nextLine = () => {
			flushLine();
			this.y -= lineHeight;
			cursorX = x;
			lineHasContent = false;
			if (this.y - size < BOTTOM_MARGIN) this.addPage();
		};

		this.room(lineHeight);

		for (const piece of pieces) {
			if (piece.newline) {
				nextLine();
				continue;
			}
			const isSpace = /^\s+$/.test(piece.text);
			if (isSpace && !lineHasContent) continue;

			const w = piece.font.widthOfTextAtSize(piece.text, size);
			if (lineHasContent && !isSpace && cursorX + w > maxX) {
				nextLine();
			}

			if (!isSpace && w > width) {
				for (const char of piece.text) {
					const cw = piece.font.widthOfTextAtSize(char, size);
					if (lineHasContent && cursorX + cw > maxX) nextLine();
					lineSpans.push({ text: char, x: cursorX, w: cw, font: piece.font, color: piece.color, link: piece.link });
					cursorX += cw;
					lineHasContent = true;
				}
				continue;
			}

			lineSpans.push({ text: piece.text, x: cursorX, w, font: piece.font, color: piece.color, link: piece.link });
			cursorX += w;
			if (!isSpace) lineHasContent = true;
		}

		flushLine();
		if (lineHasContent) this.y -= lineHeight;
		this.y -= gap;
	}

	plain(text: string, options: { size?: number; color?: Color; font?: FontKind; gap?: number; x?: number; width?: number } = {}) {
		this.runs([{ text, mono: options.font === 'mono', bold: options.font === 'bold', italic: options.font === 'italic' }], options);
	}

	blocks(tokens: Token[], indent = 0, color = INK) {
		for (const token of tokens) this.block(token, indent, color);
	}

	block(token: Token, indent: number, color: Color) {
		const x = this.left + indent;
		const width = this.width - indent;
		switch (token.type) {
			case 'heading': {
				const heading = token as Tokens.Heading;
				this.room(60);
				this.moveDown(heading.depth <= 2 ? 0.6 : 0.4);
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
				this.plain((token as Tokens.Code).text, { font: 'mono', size: 9, x, width, color: GREY });
				break;
			case 'table':
				this.table(token as Tokens.Table);
				break;
			case 'hr':
				this.moveDown(0.3);
				this.rule();
				this.moveDown(0.6);
				break;
			case 'html':
				this.plain(decode(token.raw.replace(/<[^>]*>/g, '').trim()), { x, width, color });
				break;
			default:
				break;
		}
	}

	list(list: Tokens.List, indent: number, color: Color) {
		const start = typeof list.start === 'number' ? list.start : 1;
		list.items.forEach((item, index) => {
			this.room(30);
			const marker = list.ordered ? `${start + index}.` : '-';
			this.page.drawText(drawable(marker), {
				x: this.left + indent,
				y: this.y - BODY,
				size: BODY,
				font: this.fonts.regular,
				color,
			});
			this.blocks(item.tokens, indent + 16, color);
		});
	}

	table(table: Tokens.Table) {
		this.moveDown(0.2);
		this.rule();
		this.moveDown(0.5);
		for (const row of table.rows) {
			this.room(50);
			row.forEach((cell, index) => {
				if (index === 0) this.runs(runsOf(cell.tokens, { bold: true }), { size: 9.5, gap: 2 });
				else this.runs([{ text: `${drawable(table.header[index]?.text ?? '')}: `, bold: false }, ...runsOf(cell.tokens)], { size: 9.5, color: INK, gap: 2 });
			});
			this.moveDown(0.3);
			this.rule();
			this.moveDown(0.5);
		}
	}
}

export async function renderLegalPdf(doc: LegalDoc, origin = 'https://nomi.build'): Promise<Uint8Array> {
	const locale = { locale: doc.lang as LegalLang };
	const pdf = await PDFDocument.create();
	pdf.setTitle(drawable(doc.title));
	if (doc.summary) pdf.setSubject(drawable(doc.summary));
	pdf.setAuthor(drawable(m.legal_operator_name({}, locale)));
	pdf.setLanguage(doc.lang);

	const fonts: Fonts = {
		regular: await pdf.embedFont(StandardFonts.Helvetica),
		bold: await pdf.embedFont(StandardFonts.HelveticaBold),
		italic: await pdf.embedFont(StandardFonts.HelveticaOblique),
		boldItalic: await pdf.embedFont(StandardFonts.HelveticaBoldOblique),
		mono: await pdf.embedFont(StandardFonts.Courier),
	};

	const write = new Writer(pdf, fonts, origin);

	write.plain(m.legal_eyebrow_version({ version: doc.version }, locale).toUpperCase(), { font: 'mono', size: 8, color: FAINT, gap: 8 });
	write.plain(doc.title, { font: 'bold', size: 22, gap: 6 });
	if (doc.summary) write.plain(doc.summary, { size: 11, color: GREY, gap: 6 });
	const effective = legalDate(doc.effectiveAt, doc.lang);
	const updated = legalDate(doc.publishedAt, doc.lang);
	const dates = [effective && m.legal_effective({ date: effective }, locale), updated && m.legal_updated({ date: updated }, locale)].filter(Boolean).join(' · ');
	if (dates) write.plain(dates, { size: 9, color: FAINT, gap: 6 });
	write.plain(m.legal_binding_notice({}, locale), { size: 9, color: GREY, gap: 10 });
	write.rule();
	write.moveDown(0.8);

	write.blocks(marked.lexer(doc.body, { gfm: true }));

	write.room(130);
	write.moveDown(0.8);
	write.rule();
	write.moveDown(0.6);
	write.plain(m.legal_operator({}, locale).toUpperCase(), { font: 'mono', size: 8, color: FAINT, gap: 6 });
	for (const [label, value] of [
		[m.legal_operator_company({}, locale), m.legal_operator_name({}, locale)],
		[m.legal_operator_nib({}, locale), m.legal_operator_nib_value({}, locale)],
		[m.legal_operator_address({}, locale), m.legal_operator_address_value({}, locale)],
		[m.legal_operator_contact({}, locale), m.legal_operator_contact_value({}, locale)],
	]) {
		const startY = write.y;
		write.plain(label, { size: 9.5, color: FAINT, x: write.left, width: 110, gap: 0 });
		const labelBottom = write.y;
		write.y = startY;
		write.plain(value, { size: 9.5, color: INK, x: write.left + 120, width: write.width - 120, gap: 0 });
		write.y = Math.min(write.y, labelBottom) - 4;
	}

	const pages = pdf.getPages();
	const foot = drawable(`${m.legal_operator_name({}, locale)} · ${new URL(`/legal/${doc.slug}`, origin).host}/legal/${doc.slug} · v${doc.version}`);
	pages.forEach((page, index) => {
		const y = 32;
		page.drawText(foot, { x: MARGIN, y, size: 7.5, font: fonts.regular, color: FAINT });
		const num = `${index + 1} / ${pages.length}`;
		const numWidth = fonts.regular.widthOfTextAtSize(num, 7.5);
		page.drawText(num, { x: A4_WIDTH - MARGIN - numWidth, y, size: 7.5, font: fonts.regular, color: FAINT });
	});

	return pdf.save({ useObjectStreams: false });
}
