import { sql } from './db';
import type { WikiAudience, WikiPage, WikiRevision, WikiSpace } from '$lib/domain/types';
import type { WikiPageInput } from './validate';

type Row = Record<string, any>;
const ts = (v: unknown) => (v instanceof Date ? v.toISOString() : String(v));

const mapPage = (r: Row): WikiPage => ({
	id: r.id,
	slug: r.slug,
	space: r.space as WikiSpace,
	audience: r.audience as WikiAudience,
	title: r.title,
	summary: r.summary,
	body: r.body,
	brainTab: r.brain_tab ?? null,
	position: r.position,
	updatedBy: r.updated_by ?? null,
	updatedByName: r.updated_by_name ?? null,
	createdAt: ts(r.created_at),
	updatedAt: ts(r.updated_at),
});

const mapRevision = (r: Row): WikiRevision => ({
	id: Number(r.id),
	pageId: r.page_id,
	title: r.title,
	summary: r.summary,
	body: r.body,
	note: r.note,
	editorId: r.editor_id ?? null,
	editorName: r.editor_name ?? null,
	createdAt: ts(r.created_at),
});

export async function listWikiPages(): Promise<WikiPage[]> {
	const rows = await sql()`
		SELECT p.*, u.name AS updated_by_name
		FROM wiki_pages p
		LEFT JOIN users u ON u.id = p.updated_by
		ORDER BY
			CASE p.space
				WHEN 'company' THEN 0
				WHEN 'gtm' THEN 1
				WHEN 'design' THEN 2
				ELSE 3
			END,
			p.position,
			p.id`;
	return rows.map(mapPage);
}

export async function getWikiPage(slug: string): Promise<WikiPage | null> {
	const [r] = await sql()`
		SELECT p.*, u.name AS updated_by_name
		FROM wiki_pages p
		LEFT JOIN users u ON u.id = p.updated_by
		WHERE p.slug = ${slug}`;
	return r ? mapPage(r) : null;
}

export async function listWikiRevisions(pageId: number, limit = 30): Promise<WikiRevision[]> {
	const rows = await sql()`
		SELECT r.*, u.name AS editor_name
		FROM wiki_revisions r
		LEFT JOIN users u ON u.id = r.editor_id
		WHERE r.page_id = ${pageId}
		ORDER BY r.created_at DESC, r.id DESC
		LIMIT ${limit}`;
	return rows.map(mapRevision);
}

export async function createWikiPage(input: WikiPageInput, userId: number): Promise<WikiPage> {
	const db = sql();
	const pos =
		input.position ??
		Number(
			(await db`SELECT coalesce(max(position), 0) + 1 AS next FROM wiki_pages WHERE space = ${input.space}`)[0]?.next ?? 1,
		);
	const [row] = await db`
		INSERT INTO wiki_pages (slug, space, audience, title, summary, body, brain_tab, position, updated_by)
		VALUES (${input.slug}, ${input.space}, ${input.audience}, ${input.title}, ${input.summary}, ${input.body}, ${input.brainTab}, ${pos}, ${userId})
		RETURNING id`;
	await db`
		INSERT INTO wiki_revisions (page_id, title, summary, body, note, editor_id)
		VALUES (${row.id}, ${input.title}, ${input.summary}, ${input.body}, ${input.note || 'Created page'}, ${userId})`;
	return (await getWikiPage(input.slug))!;
}

export async function updateWikiPage(currentSlug: string, input: WikiPageInput, userId: number): Promise<WikiPage | null> {
	const db = sql();
	const existing = await getWikiPage(currentSlug);
	if (!existing) return null;
	const pos = input.position ?? existing.position;
	await db`
		UPDATE wiki_pages
		SET slug = ${input.slug},
		    space = ${input.space},
		    audience = ${input.audience},
		    title = ${input.title},
		    summary = ${input.summary},
		    body = ${input.body},
		    brain_tab = ${input.brainTab},
		    position = ${pos},
		    updated_by = ${userId},
		    updated_at = now()
		WHERE id = ${existing.id}`;
	await db`
		INSERT INTO wiki_revisions (page_id, title, summary, body, note, editor_id)
		VALUES (${existing.id}, ${input.title}, ${input.summary}, ${input.body}, ${input.note || 'Updated page'}, ${userId})`;
	return await getWikiPage(input.slug);
}

export async function restoreWikiRevision(slug: string, revisionId: number, userId: number): Promise<WikiPage | null> {
	const db = sql();
	const page = await getWikiPage(slug);
	if (!page) return null;
	const [rev] = await db`SELECT * FROM wiki_revisions WHERE id = ${revisionId} AND page_id = ${page.id}`;
	if (!rev) return null;
	await db`
		UPDATE wiki_pages
		SET title = ${rev.title},
		    summary = ${rev.summary},
		    body = ${rev.body},
		    updated_by = ${userId},
		    updated_at = now()
		WHERE id = ${page.id}`;
	await db`
		INSERT INTO wiki_revisions (page_id, title, summary, body, note, editor_id)
		VALUES (${page.id}, ${rev.title}, ${rev.summary}, ${rev.body}, ${`Restored revision #${rev.id}`}, ${userId})`;
	return await getWikiPage(slug);
}

export async function deleteWikiPage(slug: string): Promise<string | null> {
	const [r] = await sql()`DELETE FROM wiki_pages WHERE slug = ${slug} RETURNING title`;
	return (r?.title as string | undefined) ?? null;
}
