import { randomBytes } from 'node:crypto';
import type postgres from 'postgres';
import {
	addDesigns,
	arrange,
	isDesign,
	isTemplate,
	LONGEST_BOARD_TITLE,
	refsOn,
	slotsIn,
	templateFor,
	type Layout,
	type Sizes,
	type TemplateKey,
	type Tile,
} from '$refs/moodboard';
import type { Problem } from './accounts';
import { sql } from './db';

export const MOST_DESIGNS = 23;

export type BoardDesign = { title: string; width: number; height: number; palette: string[] };
export type Board = Layout & { id: string; title: string; version: number; madeBy: string | null; designs: Record<string, BoardDesign> };
export type Maker = { personId: number } | { keyId: number };
type BoardRow = Omit<Board, 'designs'>;

const DELETED: Problem = { problem: 'This moodboard was deleted.' };
const notHere = (id: string): Problem => ({ problem: `The library has no design with a picture and the id "${id}".` });

async function designsFor(db: postgres.ISql, ids: string[]): Promise<Record<string, BoardDesign>> {
	const rows = await db<(BoardDesign & { id: string })[]>`
		SELECT id, title, picture_width AS width, picture_height AS height, palette
		FROM refs WHERE id = ANY(${ids}) AND state = 'live' AND picture_tag IS NOT NULL`;
	return Object.fromEntries(rows.map(({ id, ...design }) => [id, design]));
}

const dropMissing = (tiles: (Tile | null)[], designs: Sizes) => tiles.map((tile) => (isDesign(tile) && !Object.hasOwn(designs, tile.ref) ? null : tile));

async function complete(db: postgres.ISql, rows: BoardRow[]): Promise<Board[]> {
	const designs = await designsFor(db, rows.flatMap(({ tiles }) => refsOn(tiles)));
	return rows.map((row) => {
		const tiles = dropMissing(row.tiles, designs);
		return { ...row, tiles, designs: Object.fromEntries(refsOn(tiles).map((id) => [id, designs[id]])) };
	});
}

const columns = (db: postgres.ISql) => db`boards.id, title, template, tiles, version, COALESCE(agent_keys.name, people.name) AS "madeBy"
	FROM boards LEFT JOIN people ON people.id = made_by LEFT JOIN agent_keys ON agent_keys.id = made_with`;

export async function openBoard(id: string): Promise<Board | null> {
	const rows = await sql()<BoardRow[]>`SELECT ${columns(sql())} WHERE boards.id = ${id}`;
	return (await complete(sql(), [...rows]))[0] ?? null;
}

export async function listBoards(): Promise<Board[]> {
	return complete(sql(), [...(await sql()<BoardRow[]>`SELECT ${columns(sql())} ORDER BY boards.updated_at DESC, boards.id`)]);
}

export async function withDesigns(db: postgres.ISql, board: Board, refs: string[]): Promise<Board | Problem> {
	const designs = { ...board.designs, ...(await designsFor(db, refs)) };
	const missing = refs.find((ref) => !Object.hasOwn(designs, ref));
	if (missing !== undefined) return notHere(missing);
	const layout = addDesigns(board, refs, designs);
	return layout ? { ...board, ...layout, designs } : { problem: `A moodboard holds ${MOST_DESIGNS} designs at most.` };
}

function titleProblem(title: string): Problem | null {
	if (!title.trim()) return { problem: 'Give the moodboard a title.' };
	return title.trim().length > LONGEST_BOARD_TITLE ? { problem: `Use at most ${LONGEST_BOARD_TITLE} characters for the title.` } : null;
}

type NewBoard = { title: string; refs: string[]; template?: TemplateKey };

export async function makeBoard({ title, refs, template: asked }: NewBoard, by: Maker): Promise<{ id: string } | Problem> {
	const problem = titleProblem(title);
	if (problem) return problem;
	const chosen = [...new Set(refs)];
	const template = asked ?? templateFor(chosen.length);
	if (!template) return { problem: `A moodboard holds ${MOST_DESIGNS} designs at most.` };
	if (chosen.length > slotsIn(template).length) return { problem: `This template holds ${slotsIn(template).length} designs.` };
	const designs = await designsFor(sql(), chosen);
	const missing = chosen.find((ref) => !Object.hasOwn(designs, ref));
	if (missing !== undefined) return notHere(missing);
	const id = randomBytes(6).toString('hex');
	const tiles = arrange(chosen.map((ref) => ({ ref })), designs, template);
	const row = { id, title: title.trim(), template, tiles: sql().json(tiles), ...('personId' in by ? { made_by: by.personId } : { made_with: by.keyId }) };
	await sql()`INSERT INTO boards ${sql()(row)}`;
	return { id };
}

const isShare = (value: unknown): value is number => typeof value === 'number' && value >= 0 && value <= 1;

function readTile(given: unknown): Tile | null | undefined {
	if (given === null) return null;
	if (typeof given !== 'object') return undefined;
	const { ref, x, y, colour } = given as Record<string, unknown>;
	if (typeof ref === 'string' && isShare(x) && isShare(y)) return { ref, x, y };
	return typeof colour === 'string' && /^#[0-9a-f]{6}$/i.test(colour) ? { colour } : undefined;
}

function readLayout(template: unknown, given: unknown): Layout | null {
	if (!isTemplate(template) || !Array.isArray(given) || given.length !== slotsIn(template).length) return null;
	const tiles = given.map(readTile);
	if (!tiles.every((tile) => tile !== undefined)) return null;
	const refs = refsOn(tiles);
	return new Set(refs).size === refs.length ? { template, tiles } : null;
}

export type SaveAnswer = { version: number } | { isStale: true } | Problem;

export async function saveBoard(id: string, given: unknown): Promise<SaveAnswer> {
	const { title, template, tiles, version } = (given ?? {}) as Record<string, unknown>;
	const layout = readLayout(template, tiles);
	if (!layout || typeof title !== 'string' || !Number.isInteger(version)) return { problem: 'This moodboard cannot be read.' };
	const problem = titleProblem(title);
	if (problem) return problem;
	const refs = refsOn(layout.tiles);
	const known = new Set((await sql()<{ id: string }[]>`SELECT id FROM refs WHERE id = ANY(${refs})`).map((ref) => ref.id));
	const missing = refs.find((ref) => !known.has(ref));
	if (missing !== undefined) return notHere(missing);
	const row = { title: title.trim(), template: layout.template, tiles: sql().json(layout.tiles) };
	const [saved] = await sql()<{ version: number }[]>`
		UPDATE boards SET ${sql()(row)}, version = version + 1, updated_at = now()
		WHERE id = ${id} AND version = ${version as number} RETURNING version`;
	if (saved) return saved;
	return (await sql()`SELECT 1 FROM boards WHERE id = ${id}`).length ? { isStale: true } : DELETED;
}

export async function addToBoard(id: string, refs: string[]): Promise<{ id: string } | Problem> {
	return sql().begin(async (db) => {
		const rows = await db<BoardRow[]>`SELECT id, title, template, tiles, version, NULL AS "madeBy" FROM boards WHERE id = ${id} FOR UPDATE`;
		const [board] = await complete(db, [...rows]);
		if (!board) return DELETED;
		const next = await withDesigns(db, board, refs);
		if ('problem' in next) return next;
		await db`UPDATE boards SET template = ${next.template}, tiles = ${db.json(next.tiles)}, version = version + 1, updated_at = now() WHERE id = ${id}`;
		return { id };
	});
}

export async function deleteBoard(id: string): Promise<void> {
	await sql()`DELETE FROM boards WHERE id = ${id}`;
}
