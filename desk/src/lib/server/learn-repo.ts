import type { LearnIconName, LearnPage, LearnPageMeta } from '$lib/domain/learn';
import { sql } from './db';
import type { LearnPageInput, LearnPagePatch } from './validate';

type Row = Record<string, any>;
const ts = (v: unknown) => (v instanceof Date ? v.toISOString() : String(v));

const mapMeta = (r: Row): LearnPageMeta => ({
	id: r.id,
	parentId: r.parent_id ?? null,
	title: r.title,
	icon: r.icon as LearnIconName,
	position: r.position,
});

const mapPage = (r: Row): LearnPage => ({
	...mapMeta(r),
	body: r.body,
	sourceUrl: r.source_url ?? null,
	version: r.version,
	updatedByName: r.updated_by_name ?? null,
	createdAt: ts(r.created_at),
	updatedAt: ts(r.updated_at),
});

export async function listLearnPages(): Promise<LearnPageMeta[]> {
	const rows = await sql()`SELECT id, parent_id, title, icon, position FROM learn_pages ORDER BY position, id`;
	return rows.map(mapMeta);
}

export async function getLearnPage(id: number): Promise<LearnPage | null> {
	const [r] = await sql()`
		SELECT p.*, u.name AS updated_by_name
		FROM learn_pages p
		LEFT JOIN users u ON u.id = p.updated_by
		WHERE p.id = ${id}`;
	return r ? mapPage(r) : null;
}

export async function createLearnPage(input: LearnPageInput, userId: number): Promise<LearnPage> {
	const [row] = await sql()`
		INSERT INTO learn_pages (parent_id, title, icon, body, source_url, position, updated_by)
		VALUES (
			${input.parentId}, ${input.title}, ${input.icon}, ${input.body}, ${input.sourceUrl},
			(SELECT coalesce(max(position), 0) + 1 FROM learn_pages WHERE parent_id IS NOT DISTINCT FROM ${input.parentId}::int),
			${userId}
		)
		RETURNING id`;
	return (await getLearnPage(row.id))!;
}

export async function updateLearnPage(id: number, patch: LearnPagePatch, userId: number): Promise<LearnPage | 'missing' | 'conflict'> {
	const [row] = await sql()`
		UPDATE learn_pages
		SET title = coalesce(${patch.title}, title),
		    icon = coalesce(${patch.icon}, icon),
		    body = coalesce(${patch.body}, body),
		    version = version + 1,
		    updated_by = ${userId},
		    updated_at = now()
		WHERE id = ${id} AND version = ${patch.baseVersion}
		RETURNING id`;
	const page = await getLearnPage(id);
	if (!page) return 'missing';
	return row ? page : 'conflict';
}

export async function deleteLearnPage(id: number): Promise<LearnPageMeta | 'missing' | 'has-children'> {
	const db = sql();
	const [row] = await db`
		DELETE FROM learn_pages
		WHERE id = ${id} AND NOT EXISTS (SELECT 1 FROM learn_pages WHERE parent_id = ${id})
		RETURNING id, parent_id, title, icon, position`;
	if (row) return mapMeta(row);
	return (await getLearnPage(id)) ? 'has-children' : 'missing';
}
