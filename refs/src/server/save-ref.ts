import { randomBytes } from 'node:crypto';
import type postgres from 'postgres';
import { sql } from './db';
import { downloadPicture } from './download-picture';
import { savePicture } from './import-refs';
import { KnownPicture, PictureProblem } from './picture-problem';
import { pictureStore } from './pictures';
import { platform } from './platform';
import { measure, preparePicture, type PreparedPicture } from './prepare-picture';
import type { RefEdit, RefState } from './refs';
import type { RefCard } from './search';
import { hashToken, newToken } from './secrets';

const SMALLEST_WIDTH = 400;
const MOST_PIXELS = 50_000_000;
const UPLOAD_HOURS = 1;

export type NewRef = Omit<RefEdit, 'readable' | 'note'> & { maker: string; sourceUrl: string; pictureUrl?: string };
export type SavedRef = { id: string; uploadToken: string | null };
type KeptPicture = Awaited<ReturnType<typeof savePicture>>;

function checkPicture(bytes: Uint8Array): void {
	const size = measure(bytes);
	if (!size) throw new PictureProblem('This is not a picture that can be read. Send a PNG, JPEG, WebP or GIF.');
	if (size.width < SMALLEST_WIDTH) throw new PictureProblem(`The picture must be at least ${SMALLEST_WIDTH} pixels wide. This one is ${size.width}.`);
	if (Math.max(size.width, size.height) > platform.longestSide) throw new PictureProblem(`A side of the picture can be at most ${platform.longestSide} pixels. This one is ${size.width} by ${size.height}.`);
	if (size.width * size.height > MOST_PIXELS) throw new PictureProblem('The picture has more than 50 million pixels. Send a smaller one.');
}

async function readPicture(bytes: Uint8Array): Promise<PreparedPicture> {
	checkPicture(bytes);
	return preparePicture(bytes).catch((cause) => {
		throw new PictureProblem('The picture is damaged, or of a kind that cannot be read. Send it again as a PNG or JPEG.', { cause });
	});
}

async function checkIsNew(db: postgres.ISql, tag: string): Promise<void> {
	const [known] = await db<{ id: string; state: RefState }[]>`SELECT id, state FROM refs WHERE picture_tag = ${tag} ORDER BY state = 'hidden' DESC LIMIT 1`;
	if (!known) return;
	throw new KnownPicture(
		{
			live: `The library already has this picture (id ${known.id}).`,
			waiting: 'This picture is already waiting for a person to check it.',
			hidden: 'A person removed this design from the library, so it stays out.',
		}[known.state],
	);
}

async function keepPicture(id: string, bytes: Uint8Array, write: (db: postgres.ISql, picture: KeptPicture) => Promise<void>): Promise<void> {
	const prepared = await readPicture(bytes);
	await sql().begin(async (db) => {
		await db`SELECT pg_advisory_xact_lock(hashtext(${prepared.tag}))`;
		await checkIsNew(db, prepared.tag);
		await write(db, await savePicture(pictureStore(process.env), id, prepared));
	});
}

export async function saveNewRef({ sourceUrl, pictureUrl, ...plain }: NewRef, keyId: number): Promise<SavedRef> {
	const id = `n-${randomBytes(5).toString('hex')}`;
	const row = { ...plain, id, source_url: sourceUrl, state: 'waiting', saved_with: keyId };
	await sql()`DELETE FROM refs WHERE state = 'waiting' AND picture_tag IS NULL AND upload_until < now()`;
	if (pictureUrl) {
		await keepPicture(id, await downloadPicture(pictureUrl), async (db, picture) => {
			await db`INSERT INTO refs ${db({ ...row, ...picture })}`;
		});
		return { id, uploadToken: null };
	}
	const uploadToken = newToken();
	const upload = { upload_hash: hashToken(uploadToken), upload_until: new Date(Date.now() + UPLOAD_HOURS * 3_600_000) };
	await sql()`INSERT INTO refs ${sql()({ ...row, ...upload })}`;
	return { id, uploadToken };
}

const stillNeedsPicture = (db: postgres.ISql, id: string) => db`id = ${id} AND state = 'waiting' AND picture_tag IS NULL`;

const isOpenFor = (token: string) => sql()`
	upload_hash = ${hashToken(token)} AND upload_until > now() AND state = 'waiting' AND picture_tag IS NULL
	AND agent_keys.id = saved_with AND agent_keys.revoked_at IS NULL`;

export async function isUploadOpen(token: string): Promise<boolean> {
	return (await sql()`SELECT 1 FROM refs, agent_keys WHERE ${isOpenFor(token)}`).length > 0;
}

async function claimUpload(token: string): Promise<string | null> {
	const [ref] = await sql()<{ id: string }[]>`UPDATE refs SET upload_hash = NULL FROM agent_keys WHERE ${isOpenFor(token)} RETURNING refs.id`;
	return ref?.id ?? null;
}

export async function uploadPicture(token: string, bytes: Uint8Array): Promise<boolean> {
	const id = await claimUpload(token);
	if (!id) return false;
	try {
		await keepPicture(id, bytes, async (db, picture) => {
			const saved = await db`UPDATE refs SET ${db(picture)}, upload_until = NULL WHERE ${stillNeedsPicture(db, id)}`;
			if (!saved.count) throw new KnownPicture('A person removed this design before its picture arrived.');
		});
		return true;
	} catch (problem) {
		if (problem instanceof KnownPicture) await sql()`DELETE FROM refs WHERE ${stillNeedsPicture(sql(), id)}`;
		else await sql()`UPDATE refs SET upload_hash = ${hashToken(token)} WHERE ${stillNeedsPicture(sql(), id)}`;
		throw problem;
	}
}

const isReadyToCheck = () => sql()`state = 'waiting' AND picture_tag IS NOT NULL`;

export async function waitingRefs(): Promise<RefCard[]> {
	return [
		...(await sql()<RefCard[]>`
			SELECT id, title, kind, take, picture_width AS width, picture_height AS height, palette[1] AS colour
			FROM refs WHERE ${isReadyToCheck()} ORDER BY created_at, id`),
	];
}

export async function countWaiting(): Promise<number> {
	const [{ total }] = await sql()<{ total: number }[]>`SELECT count(*)::int AS total FROM refs WHERE ${isReadyToCheck()}`;
	return total;
}

export async function approveRef(id: string, personId: number): Promise<void> {
	await sql()`UPDATE refs SET state = 'live', edited_at = now(), edited_by = ${personId} WHERE id = ${id} AND ${isReadyToCheck()}`;
}
