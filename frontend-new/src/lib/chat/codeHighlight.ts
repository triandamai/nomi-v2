import type { CodeKind, CodeLine, CodeToken } from '$lib/ds/chat/code';

export type ReplySegment =
	| { kind: 'text'; text: string }
	| { kind: 'code'; code: string; language?: string; file?: string };

const KEYWORDS = new Set([
	'as',
	'async',
	'await',
	'break',
	'case',
	'catch',
	'class',
	'const',
	'continue',
	'default',
	'defer',
	'delete',
	'do',
	'else',
	'enum',
	'export',
	'extends',
	'false',
	'finally',
	'fn',
	'for',
	'from',
	'func',
	'function',
	'if',
	'impl',
	'import',
	'in',
	'instanceof',
	'interface',
	'let',
	'match',
	'mod',
	'mut',
	'new',
	'null',
	'of',
	'package',
	'private',
	'protected',
	'pub',
	'public',
	'readonly',
	'return',
	'select',
	'static',
	'struct',
	'super',
	'switch',
	'this',
	'throw',
	'trait',
	'true',
	'try',
	'type',
	'typeof',
	'undefined',
	'use',
	'var',
	'void',
	'where',
	'while',
	'yield',
]);

const HASH_COMMENT_LANGS = new Set(['python', 'py', 'bash', 'sh', 'shell', 'zsh', 'yaml', 'yml', 'toml', 'dockerfile', 'ruby', 'rb']);
const SQL_LANGS = new Set(['sql', 'postgres', 'postgresql']);
const MARKUP_LANGS = new Set(['html', 'xml', 'svg', 'svelte', 'vue', 'jsx', 'tsx']);

function parseFenceInfo(rawInfo: string): { language?: string; file?: string } {
	const trimmed = rawInfo.trim();
	if (!trimmed) return {};
	const parts = trimmed.split(/\s+/);
	const first = parts[0];
	const rest = parts.slice(1).join(' ').trim();
	if (first.includes(':') && !rest) {
		const [lang, ...fileParts] = first.split(':');
		const file = fileParts.join(':').trim();
		return {
			...(lang ? { language: lang } : {}),
			...(file ? { file } : {}),
		};
	}
	return {
		language: first,
		...(rest ? { file: rest.replace(/^title=/, '').replace(/^["']|["']$/g, '') } : {}),
	};
}

export function splitCodeSegments(text: string): ReplySegment[] {
	const normalized = text.replace(/\r\n/g, '\n');
	const lines = normalized.split('\n');
	const segments: ReplySegment[] = [];
	let textLines: string[] = [];
	let inFence = false;
	let fenceChar = '`';
	let fenceLen = 3;
	let fenceLang: string | undefined;
	let fenceFile: string | undefined;
	let codeLines: string[] = [];

	const flushText = () => {
		const joined = textLines.join('\n').trim();
		if (joined) segments.push({ kind: 'text', text: joined });
		textLines = [];
	};

	const flushCode = () => {
		segments.push({
			kind: 'code',
			code: codeLines.join('\n'),
			...(fenceLang ? { language: fenceLang } : {}),
			...(fenceFile ? { file: fenceFile } : {}),
		});
		codeLines = [];
		fenceLang = undefined;
		fenceFile = undefined;
	};

	for (const line of lines) {
		if (!inFence) {
			const open = line.match(/^\s*(`{3,}|~{3,})(.*)$/);
			if (open) {
				flushText();
				inFence = true;
				fenceChar = open[1][0];
				fenceLen = open[1].length;
				const parsed = parseFenceInfo(open[2]);
				fenceLang = parsed.language;
				fenceFile = parsed.file;
				continue;
			}
			textLines.push(line);
		} else {
			const close = line.match(/^\s*(`{3,}|~{3,})\s*$/);
			if (close && close[1][0] === fenceChar && close[1].length >= fenceLen) {
				flushCode();
				inFence = false;
				continue;
			}
			codeLines.push(line);
		}
	}

	if (inFence) flushCode();
	else flushText();

	return segments;
}

export function hasCodeBlocks(text: string): boolean {
	return splitCodeSegments(text).some((segment) => segment.kind === 'code');
}

export function isSupportReply(
	message: { agent_display_name?: string | null; content_blocks?: { kind: string; [key: string]: unknown }[] | null },
	chat?: { source?: string | null; fromSupport?: boolean },
): boolean {
	if (chat?.fromSupport || chat?.source?.toLowerCase() === 'support') return true;
	const name = message.agent_display_name?.trim().toLowerCase() ?? '';
	if (name === 'support' || name.includes('support')) return true;
	const blocks = message.content_blocks ?? [];
	return blocks.some(
		(block) =>
			block.kind === 'support' ||
			block.kind === 'support_meta' ||
			(typeof block.source === 'string' && block.source.toLowerCase() === 'support'),
	);
}

export function hasSupportGenUiMeta(message: {
	content_blocks?: { kind: string; [key: string]: unknown }[] | null;
}): boolean {
	const blocks = message.content_blocks ?? [];
	return blocks.some(
		(block) =>
			(block.kind === 'support_meta' && block.gen_ui_enabled === true) ||
			(block.kind === 'view' && block.view === 'code' && (block.gen_ui === true || block.source === 'support')),
	);
}

export function hasGenUiCodeView(message: {
	content_blocks?: { kind: string; [key: string]: unknown }[] | null;
}): boolean {
	const blocks = message.content_blocks ?? [];
	return blocks.some((block) => block.kind === 'view' && block.view === 'code');
}

export function detectFallbackLanguage(text: string): string {
	const trimmed = text.trim();
	if ((trimmed.startsWith('{') && trimmed.endsWith('}')) || (trimmed.startsWith('[') && trimmed.endsWith(']'))) {
		try {
			JSON.parse(trimmed);
			return 'json';
		} catch {
			return 'markdown';
		}
	}
	if (/^<[A-Za-z][\w:-]*[\s>]/.test(trimmed) && trimmed.includes('</')) {
		return 'html';
	}
	return 'markdown';
}

function pushToken(line: CodeToken[], text: string, kind?: CodeKind) {
	if (!text) return;
	const prev = line.at(-1);
	if (prev && prev.kind === kind) prev.text += text;
	else line.push(kind ? { text, kind } : { text });
}

function tokenizeLine(line: string, lang: string, state: { inBlockComment: boolean }): CodeLine {
	const tokens: CodeToken[] = [];
	const hashComments = HASH_COMMENT_LANGS.has(lang);
	const sqlComments = SQL_LANGS.has(lang);
	const isMarkup = MARKUP_LANGS.has(lang);
	let i = 0;

	while (i < line.length) {
		if (state.inBlockComment) {
			const endIdx = line.indexOf('*/', i);
			const endHtml = isMarkup ? line.indexOf('-->', i) : -1;
			if (endIdx >= 0 && (endHtml < 0 || endIdx < endHtml)) {
				pushToken(tokens, line.slice(i, endIdx + 2), 'comment');
				i = endIdx + 2;
				state.inBlockComment = false;
				continue;
			}
			if (endHtml >= 0) {
				pushToken(tokens, line.slice(i, endHtml + 3), 'comment');
				i = endHtml + 3;
				state.inBlockComment = false;
				continue;
			}
			pushToken(tokens, line.slice(i), 'comment');
			break;
		}

		const rest = line.slice(i);
		const ch = line[i];

		if (rest.startsWith('//') || (hashComments && ch === '#') || (sqlComments && rest.startsWith('--'))) {
			pushToken(tokens, rest, 'comment');
			break;
		}

		if (rest.startsWith('/*')) {
			const endIdx = line.indexOf('*/', i + 2);
			if (endIdx >= 0) {
				pushToken(tokens, line.slice(i, endIdx + 2), 'comment');
				i = endIdx + 2;
			} else {
				pushToken(tokens, rest, 'comment');
				state.inBlockComment = true;
				break;
			}
			continue;
		}

		if (isMarkup && rest.startsWith('<!--')) {
			const endIdx = line.indexOf('-->', i + 4);
			if (endIdx >= 0) {
				pushToken(tokens, line.slice(i, endIdx + 3), 'comment');
				i = endIdx + 3;
			} else {
				pushToken(tokens, rest, 'comment');
				state.inBlockComment = true;
				break;
			}
			continue;
		}

		if (ch === '"' || ch === "'" || ch === '`') {
			let end = i + 1;
			while (end < line.length) {
				if (line[end] === '\\' && end + 1 < line.length) {
					end += 2;
					continue;
				}
				if (line[end] === ch) {
					end += 1;
					break;
				}
				end += 1;
			}
			pushToken(tokens, line.slice(i, end), 'string');
			i = end;
			continue;
		}

		if (isMarkup && ch === '<') {
			const tagMatch = rest.match(/^<\/?([A-Za-z][\w:-]*)/);
			if (tagMatch) {
				const slash = rest.startsWith('</') ? '</' : '<';
				pushToken(tokens, slash, 'punct');
				const tagName = tagMatch[1];
				pushToken(tokens, tagName, /^[A-Z]/.test(tagName) ? 'type' : 'keyword');
				i += slash.length + tagName.length;
				continue;
			}
		}

		if (/\d/.test(ch) && (i === 0 || !/[A-Za-z_$]/.test(line[i - 1]))) {
			const numMatch = rest.match(/^(?:0x[\da-fA-F_]+|\d[\d_]*(?:\.[\d_]+)?)/);
			if (numMatch) {
				pushToken(tokens, numMatch[0], 'number');
				i += numMatch[0].length;
				continue;
			}
		}

		if (/[A-Za-z_$]/.test(ch)) {
			const idMatch = rest.match(/^[A-Za-z_$][\w$-]*/);
			if (idMatch) {
				const word = idMatch[0];
				const nextChar = line[i + word.length];
				let kind: CodeKind | undefined;
				if (KEYWORDS.has(word)) kind = 'keyword';
				else if (/^[A-Z][A-Za-z0-9_]*$/.test(word)) kind = 'type';
				else if (nextChar === '(') kind = 'fn';
				pushToken(tokens, word, kind);
				i += word.length;
				continue;
			}
		}

		if (/[{}()[\].,:;?+\-*/%=!<>&|^~]/.test(ch)) {
			pushToken(tokens, ch, 'punct');
			i += 1;
			continue;
		}

		pushToken(tokens, ch);
		i += 1;
	}

	return tokens;
}

export function tokenizeCode(code: string, language?: string): CodeLine[] {
	const lang = (language ?? '').trim().toLowerCase();
	const state = { inBlockComment: false };
	return code.replace(/\r\n/g, '\n').split('\n').map((line) => tokenizeLine(line, lang, state));
}
