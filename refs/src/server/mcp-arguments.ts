import { GROUP_KEYS, GROUPS, type GroupKey } from '$refs/categories';
import { LAST_PAGE, LONGEST_MIX, LONGEST_TEXT, UnknownCategoryError, type SearchInput } from '$refs/search-query';

const OTHER_ARGUMENTS = ['text', 'page', 'mix', 'notes_only', 'pictures'];

export class BadArgument extends Error {}

export type Arguments = Record<string, unknown>;

export function textOf(args: Arguments, name: string, longest = LONGEST_TEXT): string | undefined {
	const value = args[name];
	if (value === undefined || value === null) return undefined;
	if (typeof value !== 'string') throw new BadArgument(`"${name}" must be text.`);
	if (value.includes('\0')) throw new BadArgument(`"${name}" has a character that cannot be used.`);
	if (value.length > longest) throw new BadArgument(`"${name}" can have at most ${longest} characters.`);
	return value.replace(/\s+/g, ' ').trim() || undefined;
}

function yesOrNo(args: Arguments, name: string, otherwise: boolean): boolean {
	const value = args[name] ?? otherwise;
	if (typeof value !== 'boolean') throw new BadArgument(`"${name}" must be true or false.`);
	return value;
}

function pageOf(args: Arguments): number {
	const page = args.page ?? 1;
	if (typeof page !== 'number' || !Number.isInteger(page) || page < 1 || page > LAST_PAGE) throw new BadArgument('"page" must be a whole number from 1.');
	return page;
}

export function categoriesOf(args: Arguments, group: GroupKey): string[] | undefined {
	const given = args[group];
	if (given === undefined || given === null) return undefined;
	const values: unknown[] = Array.isArray(given) ? given : [given];
	const keys = values.map((value) => {
		if (typeof value !== 'string') throw new BadArgument(`"${group}" must be a category or a list of categories.`);
		const asked = value.trim().toLowerCase();
		const found = GROUPS[group].options.find(({ key, label }) => key === asked || label.toLowerCase() === asked);
		if (!found) throw new UnknownCategoryError(group, value);
		return found.key;
	});
	return keys.length ? [...new Set(keys)] : undefined;
}

export function refuseUnknown(args: Arguments, allowed: string[]): void {
	const unknown = Object.keys(args).find((name) => !allowed.includes(name));
	if (unknown) throw new BadArgument(`There is no "${unknown}". Use: ${allowed.join(', ')}.`);
}

export function searchArguments(args: Arguments): { input: SearchInput; withPictures: boolean } {
	refuseUnknown(args, [...GROUP_KEYS, ...OTHER_ARGUMENTS]);
	const page = pageOf(args);
	const mix = textOf(args, 'mix', LONGEST_MIX);
	if (page > 1 && !mix) throw new BadArgument('Send the "mix" of the first page too, so no design comes twice.');
	const input: SearchInput = {
		page,
		mix: mix ?? Math.random().toString(36).slice(2, 8),
		textCards: yesOrNo(args, 'notes_only', false),
		text: textOf(args, 'text'),
	};
	for (const group of GROUP_KEYS) input[group] = categoriesOf(args, group);
	return { input, withPictures: yesOrNo(args, 'pictures', true) };
}
