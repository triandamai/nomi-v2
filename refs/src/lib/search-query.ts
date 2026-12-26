import { findCategory, GROUP_KEYS, GROUPS, labelOf, type GroupKey } from './categories.ts';

export const LONGEST_TEXT = 100;
export const LAST_PAGE = 10_000;
export const LONGEST_MIX = 16;
const FIRST_WALL = 48;
const MOST_DOUBLINGS = 8;

export type SearchInput = Partial<Record<GroupKey, string[]>> & {
	text?: string;
	page: number;
	mix: string;
	textCards: boolean;
};

export type ChosenCategory = { group: GroupKey; key: string; label: string };

export class UnknownCategoryError extends Error {
	constructor(group: GroupKey, given: string) {
		const allowed = GROUPS[group].options.map((option) => option.key).join(', ');
		super(`"${given}" is not a ${GROUPS[group].label.toLowerCase()}. Choose from: ${allowed}.`);
	}
}

const valuesOf = (params: URLSearchParams, group: GroupKey): string[] => [
	...new Set(params.getAll(group).flatMap((value) => value.split(',')).filter(Boolean)),
];

export function readPage(given: string | null): number {
	const page = Number(given ?? 1);
	return Number.isInteger(page) && page >= 1 && page <= LAST_PAGE ? page : 1;
}

export function readSearch(params: URLSearchParams): SearchInput {
	const input: SearchInput = {
		page: readPage(params.get('page')),
		mix: (params.get('mix') ?? '').slice(0, LONGEST_MIX),
		textCards: params.get('cards') === '1',
	};
	for (const group of GROUP_KEYS) {
		const values = valuesOf(params, group);
		const unknown = values.find((value) => !findCategory(group, value));
		if (unknown !== undefined) throw new UnknownCategoryError(group, unknown);
		if (values.length) input[group] = values;
	}
	const text = (params.get('q') ?? '').trim().slice(0, LONGEST_TEXT);
	if (text) input.text = text;
	return input;
}

const link = (params: URLSearchParams): string => `?${params}`;

function firstPage(params: URLSearchParams): URLSearchParams {
	const next = new URLSearchParams(params);
	next.delete('page');
	return next;
}

export function toggleCategory(params: URLSearchParams, group: GroupKey, key: string): string {
	const next = firstPage(params);
	const values = valuesOf(params, group);
	const kept = values.includes(key) ? values.filter((value) => value !== key) : [...values, key];
	if (kept.length) next.set(group, kept.join(','));
	else next.delete(group);
	return link(next);
}

export function withoutCategory(params: URLSearchParams, group: GroupKey): string {
	const next = firstPage(params);
	next.delete(group);
	return link(next);
}

export function withoutFilters(params: URLSearchParams): string {
	const next = firstPage(params);
	for (const name of [...GROUP_KEYS, 'cards']) next.delete(name);
	return link(next);
}

export function withParam(params: URLSearchParams, name: 'q' | 'mix' | 'cards' | 'page', value: string | null): string {
	const next = name === 'page' ? new URLSearchParams(params) : firstPage(params);
	if (value) next.set(name, value);
	else next.delete(name);
	return link(next);
}

export function chosenCategories(input: SearchInput): ChosenCategory[] {
	return GROUP_KEYS.flatMap((group) => (input[group] ?? []).map((key) => ({ group, key, label: labelOf(group, key) })));
}

export const wallSize = (page: number, first = FIRST_WALL): number => first * 2 ** Math.min(page - 1, MOST_DOUBLINGS);
