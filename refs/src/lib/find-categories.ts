import { GROUP_KEYS, GROUPS, type GroupKey } from './categories.ts';
import type { ChosenCategory } from './search-query.ts';

const wordsOf = (text: string) => text.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);

export const optionsOf = (group: GroupKey): ChosenCategory[] => GROUPS[group].options.map(({ key, label }) => ({ group, key, label }));

export function findCategories(text: string): ChosenCategory[] {
	const asked = wordsOf(text);
	if (!asked.length) return [];
	return GROUP_KEYS.flatMap(optionsOf).filter(({ label }) => asked.every((word) => wordsOf(label).some((part) => part.startsWith(word))));
}
