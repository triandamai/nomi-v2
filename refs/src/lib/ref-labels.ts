import { findCategory, GROUP_KEYS, GROUPS } from './categories.ts';
import { UnknownCategoryError } from './search-query.ts';

export type RefLabels = {
	kind: string;
	folder: string;
	styles: string[];
	topics: string[];
	moves: string[];
	uses: string[];
	subject: string;
	character: string;
};

export const READABLE = ['', 'yes', 'partly', 'no'] as const;
export type Readable = (typeof READABLE)[number];
export type PictureNote = { readable: Readable; uses: string[]; note: string };

export function noteProblem({ readable, note }: { readable: string; note: string }): string | null {
	if (!READABLE.some((known) => known === readable)) return `"${readable}" does not say whether the screen can be read. Choose from: yes, partly, no.`;
	return (readable === 'yes' || readable === 'partly') && !note.trim() ? 'A screen that can be read has no note.' : null;
}

export function labelProblem(labels: Partial<RefLabels>): string | null {
	for (const group of GROUP_KEYS) {
		const unknown = [labels[group] ?? []].flat().find((key) => !findCategory(group, key));
		if (unknown === '' && group === 'folder') continue;
		if (unknown === '') return `Choose a ${GROUPS[group].label.toLowerCase()}.`;
		if (unknown !== undefined) return new UnknownCategoryError(group, unknown).message;
	}
	return labels.styles?.length === 0 ? 'A design needs at least one detail.' : null;
}

export function isWebAddress(address: string): boolean {
	return URL.canParse(address) && ['https:', 'http:'].includes(new URL(address).protocol);
}
