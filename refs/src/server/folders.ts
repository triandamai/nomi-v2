import type postgres from 'postgres';
import { FOLDERS, type Category } from '../lib/categories.ts';
import { labelProblem } from '../lib/ref-labels.ts';
import { sql } from './db.ts';
import { WrongRow } from './wrong-row.ts';

const COVERS = 3;
const REAL_SCREENS = ['website', 'app', 'dashboard'];

export type FolderRow = { id: string; folder: string };
export type FoldersResult = { written: number; kept: number; unknown: number };

export async function importFolders(db: postgres.Sql, rows: readonly FolderRow[]): Promise<FoldersResult> {
	for (const { id, folder } of rows) {
		const problem = labelProblem({ folder });
		if (problem) throw new WrongRow(`${id}: ${problem}`);
	}
	return db.begin(async (tx) => {
		const result: FoldersResult = { written: 0, kept: 0, unknown: 0 };
		const known = new Map((await tx<{ id: string; moved: boolean }[]>`SELECT id, folder_edited_at IS NOT NULL AS moved FROM refs FOR UPDATE`).map(({ id, moved }) => [id, moved]));
		for (const { id, folder } of rows) {
			const moved = known.get(id);
			if (moved === false) await tx`UPDATE refs SET folder = ${folder} WHERE id = ${id}`;
			result[moved === undefined ? 'unknown' : moved ? 'kept' : 'written'] += 1;
		}
		return result;
	});
}

export type Cover = { id: string; colour: string | null };
export type StyleFolder = Category & { total: number; covers: Cover[] };

export async function styleFolders(): Promise<StyleFolder[]> {
	const rows = await sql()<(Cover & { folder: string; total: number })[]>`
		SELECT folder, id, colour, total FROM (
			SELECT folder, id, palette[1] AS colour, count(*) OVER (PARTITION BY folder)::int AS total,
				row_number() OVER (PARTITION BY folder ORDER BY 'demo' = ANY(styles), kind = ANY(${REAL_SCREENS}) DESC, level DESC, md5(id)) AS place
			FROM refs WHERE state = 'live' AND picture_width IS NOT NULL AND folder <> ''
		) placed WHERE place <= ${COVERS} ORDER BY place`;
	return FOLDERS.map((folder) => {
		const own = rows.filter((row) => row.folder === folder.key);
		return { ...folder, total: own[0]?.total ?? 0, covers: own.map(({ id, colour }) => ({ id, colour })) };
	});
}
