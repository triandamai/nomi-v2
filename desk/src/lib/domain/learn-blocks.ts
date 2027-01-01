export type BlockKind = 'paragraph' | 'heading' | 'subheading' | 'bullet' | 'numbered' | 'todo' | 'quote' | 'callout' | 'code' | 'divider' | 'table';
export type CalloutTone = 'note' | 'tip' | 'warning' | 'important';

export type LearnBlock = {
	kind: BlockKind;
	text: string;
	checked: boolean;
	lang: string;
	tone: CalloutTone;
	depth: number;
	start: number;
};

const LIST_KINDS: readonly BlockKind[] = ['bullet', 'numbered', 'todo'];
export const isListKind = (kind: BlockKind) => LIST_KINDS.includes(kind);

export const newBlock = (kind: BlockKind = 'paragraph', text = '', extra: Partial<LearnBlock> = {}): LearnBlock => ({
	kind,
	text,
	checked: false,
	lang: '',
	tone: 'note',
	depth: 0,
	start: 1,
	...extra,
});

const isTableRow = (line: string | undefined) => Boolean(line?.trim().startsWith('|'));
const isTableRule = (line: string | undefined) => /^\|?(\s*:?-{3,}:?\s*\|?)+$/.test(line?.trim() ?? '') && Boolean(line?.includes('|'));
const startsTable = (lines: string[], at: number) => isTableRow(lines[at]) && isTableRule(lines[at + 1]);

function singleLineBlock(line: string): LearnBlock | null {
	const heading = line.match(/^(#{1,6})\s+(.+)$/);
	if (heading) return newBlock(heading[1].length <= 2 ? 'heading' : 'subheading', heading[2].trim());
	if (/^(-{3,}|\*{3,})$/.test(line)) return newBlock('divider');
	const todo = line.match(/^[-*+]\s+\[( |x|X)\](?:\s+(.*))?$/);
	if (todo) return newBlock('todo', todo[2] ?? '', { checked: todo[1] !== ' ' });
	const bullet = line.match(/^[-*+•]\s+(.*)$/);
	if (bullet) return newBlock('bullet', bullet[1]);
	const numbered = line.match(/^(\d+)\.\s+(.*)$/);
	if (numbered) return newBlock('numbered', numbered[2], { start: Number(numbered[1]) });
	return null;
}

const INDENT = '   ';
const indentWidth = (line: string) => line.match(/^\s*/)![0].replace(/\t/g, INDENT).length;

function listDepth(openLists: number[], width: number): number {
	while (openLists.length && openLists[openLists.length - 1] > width) openLists.pop();
	if (!openLists.length || openLists[openLists.length - 1] < width) openLists.push(width);
	return openLists.length - 1;
}

export function splitBlocks(source: string): LearnBlock[] {
	const lines = source.replace(/\r\n?/g, '\n').split('\n');
	const blocks: LearnBlock[] = [];
	let openLists: number[] = [];
	let at = 0;

	while (at < lines.length) {
		const line = lines[at].trim();
		if (!line) {
			at++;
			continue;
		}

		const fence = line.match(/^(`{3,})(\S*)$/);
		if (fence) {
			const code: string[] = [];
			at++;
			while (at < lines.length && lines[at].trim() !== fence[1]) code.push(lines[at++]);
			at++;
			blocks.push(newBlock('code', code.join('\n'), { lang: fence[2] }));
			continue;
		}

		if (startsTable(lines, at)) {
			const rows: string[] = [];
			while (isTableRow(lines[at])) rows.push(lines[at++].trim());
			blocks.push(newBlock('table', rows.join('\n')));
			continue;
		}

		if (line.startsWith('>')) {
			const quoted: string[] = [];
			while (at < lines.length && lines[at].trim().startsWith('>')) quoted.push(lines[at++].trim().replace(/^>\s?/, ''));
			const tone = quoted[0].match(/^\[!(NOTE|TIP|WARNING|IMPORTANT)\]$/i)?.[1].toLowerCase() as CalloutTone | undefined;
			blocks.push(tone ? newBlock('callout', quoted.slice(1).join('\n').trim(), { tone }) : newBlock('quote', quoted.join('\n').trim()));
			continue;
		}

		const single = singleLineBlock(line);
		if (single) {
			if (isListKind(single.kind)) {
				const opensList = !isListKind(blocks.at(-1)?.kind ?? 'paragraph');
				if (opensList) openLists = [];
				else single.start = 1;
				single.depth = listDepth(openLists, indentWidth(lines[at]));
			}
			blocks.push(single);
			at++;
			continue;
		}

		const paragraph: string[] = [];
		while (at < lines.length) {
			const next = lines[at].trim();
			if (!next || next.startsWith('>') || /^`{3,}\S*$/.test(next) || singleLineBlock(next) || startsTable(lines, at)) break;
			paragraph.push(next);
			at++;
		}
		blocks.push(newBlock('paragraph', paragraph.join('\n')));
	}
	return blocks;
}

const quoteLines = (text: string) =>
	text
		.split('\n')
		.map((line) => (line ? `> ${line}` : '>'))
		.join('\n');

function codeFence(text: string): string {
	const longest = Math.max(0, ...(text.match(/`+/g) ?? []).map((run) => run.length));
	return '`'.repeat(Math.max(3, longest + 1));
}

function blockSource(block: LearnBlock, number: number): string {
	const oneLine = block.text.replace(/\s*\n\s*/g, ' ');
	switch (block.kind) {
		case 'heading':
			return `## ${oneLine}`;
		case 'subheading':
			return `### ${oneLine}`;
		case 'bullet':
			return `- ${oneLine}`;
		case 'numbered':
			return `${number}. ${oneLine}`;
		case 'todo':
			return `- [${block.checked ? 'x' : ' '}] ${oneLine}`;
		case 'quote':
			return quoteLines(block.text);
		case 'callout':
			return quoteLines(`[!${block.tone.toUpperCase()}]\n${block.text}`);
		case 'code': {
			const fence = codeFence(block.text);
			return `${fence}${block.lang}\n${block.text}\n${fence}`;
		}
		case 'divider':
			return '---';
		default:
			return block.text;
	}
}

export const continuesList = (block: LearnBlock, previous: LearnBlock | undefined) =>
	previous !== undefined && isListKind(block.kind) && isListKind(previous.kind) && (block.kind === previous.kind || block.depth !== previous.depth);

const isBlank = (block: LearnBlock) => block.kind !== 'divider' && !block.text.trim();

export function joinBlocks(blocks: LearnBlock[]): string {
	const kept = blocks.filter((block) => !isBlank(block));
	const numbers = listNumbers(kept);
	return kept
		.map((block, at) => {
			const gap = at === 0 ? '' : continuesList(block, kept[at - 1]) ? '\n' : '\n\n';
			return gap + INDENT.repeat(block.depth) + blockSource(block, numbers[at]);
		})
		.join('');
}

export function listNumbers(blocks: LearnBlock[]): number[] {
	let counts: number[] = [];
	return blocks.map(({ kind, depth, start }) => {
		if (!isListKind(kind)) counts = [];
		if (kind !== 'numbered') {
			counts = counts.slice(0, depth);
			return 0;
		}
		counts = counts.slice(0, depth + 1);
		return (counts[depth] = counts[depth] === undefined ? start : counts[depth] + 1);
	});
}

export const isDrawing = (text: string) => /[\u2500-\u257f]|^\s*\||\S {3,}\S/m.test(text);

const SHORTCUTS: [RegExp, BlockKind][] = [
	[/^#{1,2} /, 'heading'],
	[/^### /, 'subheading'],
	[/^\[ ?\] /, 'todo'],
	[/^[-*] /, 'bullet'],
	[/^1\. /, 'numbered'],
	[/^> /, 'quote'],
	[/^```/, 'code'],
	[/^---$/, 'divider'],
];

export function typedShortcut(text: string): { kind: BlockKind; text: string } | null {
	for (const [pattern, kind] of SHORTCUTS) {
		if (pattern.test(text)) return { kind, text: text.replace(pattern, '') };
	}
	return null;
}
