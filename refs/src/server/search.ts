import type postgres from 'postgres';
import { GROUP_KEYS, GROUPS, type GroupKey } from '$refs/categories';
import type { SearchInput } from '$refs/search-query';
import { sql } from './db';

export type { SearchInput };

const PAGE_SIZE = 48;

export type RefCard = {
	id: string;
	title: string;
	kind: string;
	take: string;
	width: number | null;
	height: number | null;
	colour: string | null;
};

export type WiderSearch = { without: GroupKey | 'text'; total: number };
export type SearchPage = { refs: RefCard[]; total: number; pageCount: number; wider: WiderSearch[] };
export type CategoryCounts = Record<GroupKey, Record<string, number>>;

type Condition = postgres.PendingQuery<postgres.Row[]>;

const LISTS = ['styles', 'topics', 'moves', 'uses'] as const;
const isList = (group: GroupKey): group is (typeof LISTS)[number] => (LISTS as readonly string[]).includes(group);

function groupCondition(group: GroupKey, values: string[]): Condition {
	const db = sql();
	if (!isList(group)) return db`${db(group)} = ANY(${values})`;
	return GROUPS[group].picks === 'all' ? db`${db(group)} @> ${values}` : db`${db(group)} && ${values}`;
}

const literal = (word: string) => `%${word.replace(/[\\%_]/g, '\\$&')}%`;

function conditions(input: SearchInput, without?: GroupKey | 'text'): Condition {
	const db = sql();
	const parts = [input.textCards ? db`picture_width IS NULL` : db`picture_width IS NOT NULL`];
	for (const group of GROUP_KEYS) {
		const values = input[group];
		if (values?.length && group !== without) parts.push(groupCondition(group, values));
	}
	if (input.text && without !== 'text') {
		for (const word of input.text.split(/\s+/)) parts.push(db`concat_ws(' ', title, maker, take, skip) ILIKE ${literal(word)}`);
	}
	return parts.reduce((all, part) => db`${all} AND ${part}`, db`state = 'live'`);
}

async function countOf(input: SearchInput, without?: GroupKey | 'text'): Promise<number> {
	const [row] = await sql()<{ total: number }[]>`SELECT count(*)::int AS total FROM refs WHERE ${conditions(input, without)}`;
	return row.total;
}

async function widerSearches(input: SearchInput): Promise<WiderSearch[]> {
	const asked = [...GROUP_KEYS.filter((group) => input[group]?.length), ...(input.text ? (['text'] as const) : [])];
	if (asked.length < 2) return [];
	const counts = await Promise.all(asked.map(async (without) => ({ without, total: await countOf(input, without) })));
	return counts.filter(({ total }) => total > 0);
}

export async function searchRefs(input: SearchInput, pageSize = PAGE_SIZE): Promise<SearchPage> {
	const db = sql();
	const [total, refs] = await Promise.all([
		countOf(input),
		db<RefCard[]>`
			SELECT id, title, kind, take, picture_width AS width, picture_height AS height, palette[1] AS colour
			FROM refs WHERE ${conditions(input)}
			ORDER BY md5(${input.mix} || id), id
			LIMIT ${pageSize} OFFSET ${(input.page - 1) * pageSize}`,
	]);
	return { refs: [...refs], total, pageCount: Math.ceil(total / pageSize), wider: total ? [] : await widerSearches(input) };
}

async function countGroup(input: SearchInput, group: GroupKey): Promise<Record<string, number>> {
	const db = sql();
	const where = conditions(input, GROUPS[group].picks === 'any' ? group : undefined);
	const rows = isList(group)
		? await db<{ key: string; total: number }[]>`SELECT key, count(*)::int AS total FROM refs, unnest(${db(group)}) AS key WHERE ${where} GROUP BY key`
		: await db<{ key: string; total: number }[]>`SELECT ${db(group)} AS key, count(*)::int AS total FROM refs WHERE ${where} GROUP BY 1`;
	return Object.fromEntries(rows.map(({ key, total }) => [key, total]));
}

export async function countCategories(input: SearchInput): Promise<CategoryCounts> {
	const counted = await Promise.all(GROUP_KEYS.map(async (group) => [group, await countGroup(input, group)] as const));
	return Object.fromEntries(counted) as CategoryCounts;
}

export type Matches = { total: number; counts: CategoryCounts };

export async function countMatches(input: SearchInput): Promise<Matches> {
	const [total, counts] = await Promise.all([countOf(input), countCategories(input)]);
	return { total, counts };
}
