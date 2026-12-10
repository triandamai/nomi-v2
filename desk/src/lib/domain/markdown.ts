export type MdInline =
	| { type: 'text'; text: string }
	| { type: 'strong'; children: MdInline[] }
	| { type: 'em'; children: MdInline[] }
	| { type: 'strike'; children: MdInline[] }
	| { type: 'code'; text: string }
	| { type: 'link'; href: string; children: MdInline[] };

export type MdListItem = {
	checked: boolean | null;
	inlines: MdInline[];
};

export type MdCalloutKind = 'note' | 'tip' | 'warning' | 'important';

export type MdBlock =
	| { type: 'heading'; level: 1 | 2 | 3 | 4; id: string; text: string; inlines: MdInline[] }
	| { type: 'paragraph'; inlines: MdInline[] }
	| { type: 'code'; lang: string; code: string }
	| { type: 'callout'; kind: MdCalloutKind; title: string; paragraphs: MdInline[][] }
	| { type: 'blockquote'; paragraphs: MdInline[][] }
	| { type: 'list'; ordered: boolean; items: MdListItem[] }
	| { type: 'table'; headers: MdInline[][]; rows: MdInline[][][] }
	| { type: 'hr' };

export type TocHeading = {
	level: 2 | 3;
	id: string;
	text: string;
};

export type ParsedMarkdown = {
	blocks: MdBlock[];
	toc: TocHeading[];
	readingMinutes: number;
};

const CALLOUT_LABELS: Record<MdCalloutKind, string> = {
	note: 'Note',
	tip: 'Tip',
	warning: 'Warning',
	important: 'Important',
};

export function isSafeHref(raw: string): boolean {
	const href = raw.trim();
	if (!href) return false;
	if (href.startsWith('/') && !href.startsWith('//')) return true;
	if (href.startsWith('#')) return true;
	return /^(https?:|mailto:)/i.test(href);
}

function headingSlug(raw: string, used: Map<string, number>): string {
	const base =
		raw
			.toLowerCase()
			.replace(/[^a-z0-9\s-]/g, '')
			.trim()
			.replace(/\s+/g, '-') || 'section';
	const count = used.get(base) ?? 0;
	used.set(base, count + 1);
	return count === 0 ? base : `${base}-${count}`;
}

export function parseInlines(input: string): MdInline[] {
	const out: MdInline[] = [];
	let i = 0;

	const pushText = (text: string) => {
		if (!text) return;
		const last = out[out.length - 1];
		if (last?.type === 'text') last.text += text;
		else out.push({ type: 'text', text });
	};

	while (i < input.length) {
		if (input[i] === '`') {
			const end = input.indexOf('`', i + 1);
			if (end > i) {
				out.push({ type: 'code', text: input.slice(i + 1, end) });
				i = end + 1;
				continue;
			}
		}

		if (input[i] === '[') {
			const closeBracket = input.indexOf(']', i + 1);
			if (closeBracket > i && input[closeBracket + 1] === '(') {
				let depth = 1;
				let closeParen = closeBracket + 2;
				while (closeParen < input.length && depth > 0) {
					if (input[closeParen] === '(') depth++;
					else if (input[closeParen] === ')') depth--;
					if (depth > 0) closeParen++;
				}
				if (depth === 0) {
					const label = input.slice(i + 1, closeBracket);
					const href = input.slice(closeBracket + 2, closeParen).trim();
					if (isSafeHref(href)) {
						out.push({ type: 'link', href, children: parseInlines(label) });
					} else {
						pushText(label);
					}
					i = closeParen + 1;
					continue;
				}
			}
		}

		if (input.startsWith('**', i)) {
			const end = input.indexOf('**', i + 2);
			if (end > i + 2) {
				out.push({ type: 'strong', children: parseInlines(input.slice(i + 2, end)) });
				i = end + 2;
				continue;
			}
		}

		if (input.startsWith('~~', i)) {
			const end = input.indexOf('~~', i + 2);
			if (end > i + 2) {
				out.push({ type: 'strike', children: parseInlines(input.slice(i + 2, end)) });
				i = end + 2;
				continue;
			}
		}

		if (input[i] === '*' && input[i + 1] !== '*' && input[i + 1] !== ' ') {
			const end = input.indexOf('*', i + 1);
			if (end > i + 1 && input[end - 1] !== ' ') {
				out.push({ type: 'em', children: parseInlines(input.slice(i + 1, end)) });
				i = end + 1;
				continue;
			}
		}

		pushText(input[i]);
		i++;
	}

	return out;
}

function splitTableRow(line: string): string[] {
	const trimmed = line.trim().replace(/^\|/, '').replace(/\|$/, '');
	return trimmed.split('|').map((cell) => cell.trim());
}

function isTableSeparator(line: string): boolean {
	const cells = splitTableRow(line);
	return cells.length > 0 && cells.every((c) => /^:?-{3,}:?$/.test(c));
}

function stripInlineSyntax(raw: string): string {
	return raw
		.replace(/\[([^\]]+)\]\([^)]+\)/g, '$1')
		.replace(/[*`~]/g, '')
		.trim();
}

export function parseMarkdown(source: string): ParsedMarkdown {
	const lines = source.replace(/\r\n?/g, '\n').split('\n');
	const blocks: MdBlock[] = [];
	const toc: TocHeading[] = [];
	const usedIds = new Map<string, number>();

	let idx = 0;

	const isBlockBoundary = (line: string) => {
		const t = line.trim();
		if (!t) return true;
		if (/^```/.test(t)) return true;
		if (/^#{1,4}\s+/.test(t)) return true;
		if (/^(-{3,}|\*{3,})$/.test(t)) return true;
		if (/^>\s?/.test(t)) return true;
		if (/^[-*+]\s+/.test(t)) return true;
		if (/^\d+\.\s+/.test(t)) return true;
		return false;
	};

	while (idx < lines.length) {
		const line = lines[idx];
		const trimmed = line.trim();

		if (!trimmed) {
			idx++;
			continue;
		}

		const fence = trimmed.match(/^```(\S*)\s*$/);
		if (fence) {
			const lang = fence[1] ?? '';
			idx++;
			const codeLines: string[] = [];
			while (idx < lines.length && !/^\s*```\s*$/.test(lines[idx])) {
				codeLines.push(lines[idx]);
				idx++;
			}
			if (idx < lines.length) idx++;
			blocks.push({ type: 'code', lang, code: codeLines.join('\n') });
			continue;
		}

		if (/^(-{3,}|\*{3,})$/.test(trimmed)) {
			blocks.push({ type: 'hr' });
			idx++;
			continue;
		}

		const heading = trimmed.match(/^(#{1,4})\s+(.+)$/);
		if (heading) {
			const level = heading[1].length as 1 | 2 | 3 | 4;
			const rawText = heading[2].trim();
			const plain = stripInlineSyntax(rawText);
			const id = headingSlug(plain, usedIds);
			blocks.push({ type: 'heading', level, id, text: plain, inlines: parseInlines(rawText) });
			if (level === 2 || level === 3) toc.push({ level, id, text: plain });
			idx++;
			continue;
		}

		if (trimmed.startsWith('|') && idx + 1 < lines.length && isTableSeparator(lines[idx + 1])) {
			const headers = splitTableRow(trimmed).map(parseInlines);
			idx += 2;
			const rows: MdInline[][][] = [];
			while (idx < lines.length && lines[idx].trim().startsWith('|')) {
				const cells = splitTableRow(lines[idx]).map(parseInlines);
				while (cells.length < headers.length) cells.push([]);
				rows.push(cells.slice(0, headers.length));
				idx++;
			}
			blocks.push({ type: 'table', headers, rows });
			continue;
		}

		if (/^>\s?/.test(trimmed)) {
			const quoteLines: string[] = [];
			while (idx < lines.length && /^>\s?/.test(lines[idx].trim())) {
				quoteLines.push(lines[idx].trim().replace(/^>\s?/, ''));
				idx++;
			}
			const first = quoteLines[0]?.trim() ?? '';
			const calloutMatch = first.match(/^\[!(NOTE|TIP|WARNING|IMPORTANT)\]$/i);
			if (calloutMatch) {
				const kind = calloutMatch[1].toLowerCase() as MdCalloutKind;
				const bodyLines = quoteLines.slice(1).filter((l, pos) => !(pos === 0 && !l.trim()));
				const paragraphs = bodyLines
					.join('\n')
					.split(/\n{2,}/)
					.map((p) => p.replace(/\n/g, ' ').trim())
					.filter(Boolean)
					.map(parseInlines);
				blocks.push({ type: 'callout', kind, title: CALLOUT_LABELS[kind], paragraphs });
			} else {
				const paragraphs = quoteLines
					.join('\n')
					.split(/\n{2,}/)
					.map((p) => p.replace(/\n/g, ' ').trim())
					.filter(Boolean)
					.map(parseInlines);
				blocks.push({ type: 'blockquote', paragraphs });
			}
			continue;
		}

		if (/^[-*+]\s+/.test(trimmed)) {
			const items: MdListItem[] = [];
			while (idx < lines.length && /^[-*+]\s+/.test(lines[idx].trim())) {
				const body = lines[idx].trim().replace(/^[-*+]\s+/, '');
				const task = body.match(/^\[( |x|X)\]\s+(.*)$/);
				if (task) {
					items.push({ checked: task[1].toLowerCase() === 'x', inlines: parseInlines(task[2]) });
				} else {
					items.push({ checked: null, inlines: parseInlines(body) });
				}
				idx++;
			}
			blocks.push({ type: 'list', ordered: false, items });
			continue;
		}

		if (/^\d+\.\s+/.test(trimmed)) {
			const items: MdListItem[] = [];
			while (idx < lines.length && /^\d+\.\s+/.test(lines[idx].trim())) {
				const body = lines[idx].trim().replace(/^\d+\.\s+/, '');
				items.push({ checked: null, inlines: parseInlines(body) });
				idx++;
			}
			blocks.push({ type: 'list', ordered: true, items });
			continue;
		}

		const paraLines: string[] = [];
		while (idx < lines.length && !isBlockBoundary(lines[idx])) {
			if (lines[idx].trim().startsWith('|') && idx + 1 < lines.length && isTableSeparator(lines[idx + 1])) break;
			paraLines.push(lines[idx].trim());
			idx++;
		}
		if (paraLines.length) {
			blocks.push({ type: 'paragraph', inlines: parseInlines(paraLines.join(' ')) });
		}
	}

	const words = source.trim().split(/\s+/).filter(Boolean).length;
	const readingMinutes = Math.max(1, Math.ceil(words / 180));
	return { blocks, toc, readingMinutes };
}
