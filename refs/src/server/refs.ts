import { labelProblem, type RefLabels } from '$refs/ref-labels';
import { sql } from './db';
import type { RefCard } from './search';

const LONGEST = { title: 80, take: 300, skip: 300 } as const;

export type RefState = 'waiting' | 'live' | 'hidden';
export type OpenedRef = RefLabels & {
	id: string;
	title: string;
	maker: string;
	sourceUrl: string | null;
	take: string;
	skip: string;
	palette: string[];
	width: number | null;
	height: number | null;
	state: RefState;
	editedBy: string | null;
	editedAt: Date | null;
};
export type RefEdit = RefLabels & { title: string; take: string; skip: string };

export async function openRef(id: string): Promise<OpenedRef | null> {
	const [ref] = await sql()<OpenedRef[]>`
		SELECT refs.id, title, maker, source_url AS "sourceUrl", take, skip, palette, picture_width AS width, picture_height AS height,
			kind, styles, topics, moves, subject, character, state, people.name AS "editedBy", edited_at AS "editedAt"
		FROM refs LEFT JOIN people ON people.id = edited_by WHERE refs.id = ${id}`;
	return ref ?? null;
}

const isSimilar = ({ id, kind, subject, styles }: OpenedRef) => sql()`
	state = 'live' AND picture_width IS NOT NULL AND id <> ${id} AND kind = ${kind} AND (subject = ${subject} OR styles && ${styles})`;

export async function similarRefs(ref: OpenedRef, count: number): Promise<RefCard[]> {
	return [
		...(await sql()<RefCard[]>`
			SELECT id, title, kind, take, picture_width AS width, picture_height AS height, palette[1] AS colour
			FROM refs WHERE ${isSimilar(ref)}
			ORDER BY (subject = ${ref.subject} AND styles && ${ref.styles}) DESC,
				cardinality(ARRAY(SELECT unnest(topics) INTERSECT SELECT unnest(${ref.topics}::text[]))) DESC, md5(${ref.id} || id), id
			LIMIT ${count}`),
	];
}

export async function countSimilar(ref: OpenedRef): Promise<number> {
	const [{ total }] = await sql()<{ total: number }[]>`SELECT count(*)::int AS total FROM refs WHERE ${isSimilar(ref)}`;
	return total;
}

function editProblem(edit: RefEdit): string | null {
	if (!edit.title.trim()) return 'Give it a title.';
	for (const [field, longest] of Object.entries(LONGEST) as [keyof typeof LONGEST, number][]) {
		if (edit[field].length > longest) return `Keep the ${field} under ${longest} characters.`;
	}
	return labelProblem(edit);
}

export async function saveRef(id: string, edit: RefEdit, personId: number): Promise<string | null> {
	const problem = editProblem(edit);
	if (problem) return problem;
	const { kind, styles, topics, moves, subject, character } = edit;
	const row = { kind, styles, topics, moves, subject, character, title: edit.title.trim(), take: edit.take.trim(), skip: edit.skip.trim(), edited_by: personId };
	await sql()`UPDATE refs SET ${sql()(row)}, edited_at = now() WHERE id = ${id}`;
	return null;
}

export async function setRemoved(id: string, removed: boolean, personId: number): Promise<void> {
	await sql()`UPDATE refs SET state = ${removed ? 'hidden' : 'live'}, edited_at = now(), edited_by = ${personId} WHERE id = ${id}`;
}

export async function removedRefs(): Promise<{ id: string; title: string; kind: string }[]> {
	return [...(await sql()<{ id: string; title: string; kind: string }[]>`SELECT id, title, kind FROM refs WHERE state = 'hidden' ORDER BY edited_at DESC NULLS LAST, id`)];
}

export async function pictureTag(id: string): Promise<string | null> {
	const [row] = await sql()<{ tag: string | null }[]>`SELECT picture_tag AS tag FROM refs WHERE id = ${id} AND state = 'live'`;
	return row?.tag ?? null;
}
