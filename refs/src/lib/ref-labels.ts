import { findCategory, GROUP_KEYS, GROUPS } from './categories.ts';
import { UnknownCategoryError } from './search-query.ts';

export type RefLabels = {
	kind: string;
	styles: string[];
	topics: string[];
	moves: string[];
	subject: string;
	character: string;
};

export function labelProblem(labels: RefLabels): string | null {
	for (const group of GROUP_KEYS) {
		const unknown = [labels[group]].flat().find((key) => !findCategory(group, key));
		if (unknown === '') return `Choose a ${GROUPS[group].label.toLowerCase()}.`;
		if (unknown !== undefined) return new UnknownCategoryError(group, unknown).message;
	}
	return labels.styles.length ? null : 'A design needs at least one style.';
}

export function isWebAddress(address: string): boolean {
	return URL.canParse(address) && ['https:', 'http:'].includes(new URL(address).protocol);
}
