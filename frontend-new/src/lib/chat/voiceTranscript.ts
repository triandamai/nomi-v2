export type SpeechAlternativeLike = {
	transcript?: string;
};

export type SpeechResultLike = {
	isFinal?: boolean;
	length?: number;
	[index: number]: SpeechAlternativeLike | undefined;
};

export type SpeechResultListLike = ArrayLike<SpeechResultLike>;

type ParsedSegment = {
	raw: string;
	words: string[];
	norm: string[];
};

function normalizeWord(word: string): string {
	return word.toLowerCase().replace(/^[^\p{L}\p{N}@]+|[^\p{L}\p{N}]+$/gu, '');
}

function parseSegment(raw: string): ParsedSegment | null {
	const cleaned = raw.trim().replace(/\s+/g, ' ');
	if (!cleaned) return null;
	const words = cleaned.split(' ').filter(Boolean);
	const norm = words.map(normalizeWord);
	if (norm.every((token) => token.length === 0)) return null;
	return { raw: cleaned, words, norm };
}

function arraysEqual(a: string[], b: string[]): boolean {
	if (a.length !== b.length) return false;
	for (let i = 0; i < a.length; i++) {
		if (a[i] !== b[i]) return false;
	}
	return true;
}

function startsWithTokens(full: string[], prefix: string[]): boolean {
	if (prefix.length === 0 || prefix.length > full.length) return false;
	for (let i = 0; i < prefix.length; i++) {
		if (full[i] !== prefix[i]) return false;
	}
	return true;
}

function suffixPrefixOverlap(accNorm: string[], nextNorm: string[]): number {
	const maxOverlap = Math.min(accNorm.length, nextNorm.length);
	for (let k = maxOverlap; k >= 2; k--) {
		let matches = true;
		for (let i = 0; i < k; i++) {
			if (accNorm[accNorm.length - k + i] !== nextNorm[i]) {
				matches = false;
				break;
			}
		}
		if (matches) return k;
	}
	return 0;
}

export function mergeSpeechSegments(segments: string[]): string {
	const accepted: ParsedSegment[] = [];

	for (const raw of segments) {
		const next = parseSegment(raw);
		if (!next) continue;

		if (accepted.length === 0) {
			accepted.push(next);
			continue;
		}

		const prev = accepted[accepted.length - 1];
		const accNorm = accepted.flatMap((item) => item.norm);

		if (arraysEqual(next.norm, accNorm)) {
			if (accepted.length === 1 && next.raw !== prev.raw) {
				accepted[0] = next;
			}
			continue;
		}

		if (startsWithTokens(next.norm, accNorm)) {
			accepted.length = 0;
			accepted.push(next);
			continue;
		}

		if (startsWithTokens(accNorm, next.norm)) {
			continue;
		}

		if (arraysEqual(next.norm, prev.norm)) {
			if (next.raw !== prev.raw) {
				accepted[accepted.length - 1] = next;
			}
			continue;
		}

		if (startsWithTokens(next.norm, prev.norm)) {
			accepted[accepted.length - 1] = next;
			continue;
		}

		if (startsWithTokens(prev.norm, next.norm)) {
			continue;
		}

		const overlap = suffixPrefixOverlap(accNorm, next.norm);
		if (overlap >= 2) {
			const tailWords = next.words.slice(overlap);
			const tail = parseSegment(tailWords.join(' '));
			if (tail) accepted.push(tail);
			continue;
		}

		accepted.push(next);
	}

	return accepted.map((item) => item.raw).join(' ').trim();
}

export function extractSpeechTranscript(results: SpeechResultListLike): string {
	const segments: string[] = [];
	for (let i = 0; i < results.length; i++) {
		const text = results[i]?.[0]?.transcript?.trim();
		if (text) segments.push(text);
	}
	return mergeSpeechSegments(segments);
}

export function composeDictationDraft(base: string, spoken: string): string {
	const cleanSpoken = spoken.trim();
	if (!cleanSpoken) return base;
	const cleanBase = base.trimEnd();
	return cleanBase ? `${cleanBase} ${cleanSpoken}` : cleanSpoken;
}
