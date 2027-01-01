import { labelProblem, noteProblem, type RefLabels } from '$refs/ref-labels';
import { sql } from './db';
import type { RefCard } from './search';

export const LONGEST = { title: 80, take: 300, skip: 300, note: 3000 } as const;

export type RefState = 'waiting' | 'live' | 'hidden';
export type OpenedRef = RefLabels & {
	id: string;
	title: string;
	maker: string;
	sourceUrl: string | null;
	take: string;
	skip: string;
	readable: string;
	note: string;
	palette: string[];
	width: number | null;
	height: number | null;
	state: RefState;
	savedBy: string | null;
	editedBy: string | null;
	editedAt: Date | null;
};
export type RefEdit = RefLabels & { title: string; take: string; skip: string; readable: string; note: string };

export async function openRef(id: string): Promise<OpenedRef | null> {
	const [ref] = await sql()<OpenedRef[]>`
		SELECT refs.id, title, maker, source_url AS "sourceUrl", take, skip, readable, note, palette, picture_width AS width, picture_height AS height,
			kind, folder, refs.uses, styles, topics, moves, subject, character, state, agent_keys.name AS "savedBy", people.name AS "editedBy", edited_at AS "editedAt"
		FROM refs LEFT JOIN people ON people.id = edited_by LEFT JOIN agent_keys ON agent_keys.id = saved_with WHERE refs.id = ${id}`;
	return ref ?? null;
}

export type RefNotes = RefLabels & { id: string; title: string; take: string; skip: string };

export async function describeRefs(ids: string[]): Promise<RefNotes[]> {
	return [
		...(await sql()<RefNotes[]>`
			SELECT id, title, take, skip, kind, folder, uses, styles, topics, moves, subject, character
			FROM refs WHERE id = ANY(${ids}) AND state = 'live' ORDER BY array_position(${ids}::text[], id)`),
	];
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
	return labelProblem(edit) ?? noteProblem(edit);
}

export async function saveRef(id: string, edit: RefEdit, personId: number): Promise<string | null> {
	const problem = editProblem(edit);
	if (problem) return problem;
	const { kind, folder, styles, topics, moves, subject, character, uses, readable } = edit;
	const note = edit.note.replace(/\r\n/g, '\n').trim();
	const row = { kind, folder, styles, topics, moves, subject, character, uses, readable, note, title: edit.title.trim(), take: edit.take.trim(), skip: edit.skip.trim(), edited_by: personId };
	await sql()`
		UPDATE refs SET ${sql()(row)}, edited_at = now(),
			note_edited_at = CASE WHEN (uses, readable, note) IS DISTINCT FROM (${uses}::text[], ${readable}::text, ${note}::text) THEN now() ELSE note_edited_at END,
			folder_edited_at = CASE WHEN folder <> ${folder} THEN now() ELSE folder_edited_at END
		WHERE id = ${id}`;
	return null;
}

export async function setRemoved(ids: string[], removed: boolean, personId: number): Promise<void> {
	await sql()`
		UPDATE refs SET state = ${removed ? 'hidden' : 'live'}, edited_at = now(), edited_by = ${personId}
		WHERE id = ANY(${ids}) AND (state = 'hidden') = ${!removed}`;
}

export type RemovedRef = { id: string; title: string; hasPicture: boolean };

export async function removedRefs(): Promise<RemovedRef[]> {
	return [...(await sql()<RemovedRef[]>`SELECT id, title, picture_tag IS NOT NULL AS "hasPicture" FROM refs WHERE state = 'hidden' ORDER BY edited_at DESC NULLS LAST, id`)];
}

export async function pictureTag(id: string, where: 'library' | 'removed' = 'library'): Promise<string | null> {
	const [row] = await sql()<{ tag: string | null }[]>`SELECT picture_tag AS tag FROM refs WHERE id = ${id} AND (state = 'hidden') = ${where === 'removed'}`;
	return row?.tag ?? null;
}
