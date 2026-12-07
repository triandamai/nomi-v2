import { createCipheriv, createDecipheriv, createHash, randomBytes } from 'node:crypto';
import type { FileKind, GoogleConnectionInfo } from '$lib/domain/types';
import { sql } from './db';

const GOOGLE_AUTH_ENDPOINT = 'https://accounts.google.com/o/oauth2/v2/auth';
const GOOGLE_TOKEN_ENDPOINT = 'https://oauth2.googleapis.com/token';
const GOOGLE_USERINFO_ENDPOINT = 'https://www.googleapis.com/oauth2/v2/userinfo';
const GOOGLE_REVOKE_ENDPOINT = 'https://oauth2.googleapis.com/revoke';
const GOOGLE_DRIVE_API = 'https://www.googleapis.com/drive/v3';
const GOOGLE_DRIVE_UPLOAD = 'https://www.googleapis.com/upload/drive/v3';

export const GOOGLE_DRIVE_SCOPE = 'openid email https://www.googleapis.com/auth/drive.file';

export class GoogleDriveError extends Error {
	constructor(
		public status: number,
		message: string,
	) {
		super(message);
	}
}

export function isGoogleDriveConfigured(): boolean {
	return Boolean(process.env.GOOGLE_CLIENT_ID?.trim() && process.env.GOOGLE_CLIENT_SECRET?.trim());
}

function cipherKey(): Buffer {
	const raw = process.env.DESK_TOKEN_SECRET?.trim() || process.env.GOOGLE_CLIENT_SECRET?.trim() || process.env.DATABASE_URL || 'nomi-portal-local-key';
	return createHash('sha256').update(raw).digest();
}

export function encryptToken(plain: string): string {
	const iv = randomBytes(12);
	const cipher = createCipheriv('aes-256-gcm', cipherKey(), iv);
	const enc = Buffer.concat([cipher.update(plain, 'utf8'), cipher.final()]);
	const tag = cipher.getAuthTag();
	return `${iv.toString('base64url')}.${tag.toString('base64url')}.${enc.toString('base64url')}`;
}

export function decryptToken(encoded: string): string {
	const [ivB64, tagB64, dataB64] = encoded.split('.');
	if (!ivB64 || !tagB64 || !dataB64) throw new Error('Invalid encrypted token');
	const decipher = createDecipheriv('aes-256-gcm', cipherKey(), Buffer.from(ivB64, 'base64url'));
	decipher.setAuthTag(Buffer.from(tagB64, 'base64url'));
	return Buffer.concat([decipher.update(Buffer.from(dataB64, 'base64url')), decipher.final()]).toString('utf8');
}

export function buildGoogleAuthUrl(origin: string, state: string): string {
	const clientId = process.env.GOOGLE_CLIENT_ID?.trim();
	if (!clientId) throw new GoogleDriveError(503, 'Google Drive OAuth is not configured on this server yet.');
	const redirectUri = `${origin.replace(/\/$/, '')}/api/auth/google/callback`;
	const domain = process.env.DESK_EMAIL_DOMAIN?.trim() || 'nomi.build';
	const params = new URLSearchParams({
		client_id: clientId,
		redirect_uri: redirectUri,
		response_type: 'code',
		scope: GOOGLE_DRIVE_SCOPE,
		access_type: 'offline',
		prompt: 'consent',
		include_granted_scopes: 'true',
		hd: domain,
		state,
	});
	return `${GOOGLE_AUTH_ENDPOINT}?${params.toString()}`;
}

export async function exchangeGoogleCode(origin: string, code: string, userId: number): Promise<{ email: string }> {
	const clientId = process.env.GOOGLE_CLIENT_ID?.trim();
	const clientSecret = process.env.GOOGLE_CLIENT_SECRET?.trim();
	if (!clientId || !clientSecret) throw new GoogleDriveError(503, 'Google Drive OAuth is not configured.');

	const redirectUri = `${origin.replace(/\/$/, '')}/api/auth/google/callback`;
	const tokenRes = await fetch(GOOGLE_TOKEN_ENDPOINT, {
		method: 'POST',
		headers: { 'content-type': 'application/x-www-form-urlencoded' },
		body: new URLSearchParams({
			code,
			client_id: clientId,
			client_secret: clientSecret,
			redirect_uri: redirectUri,
			grant_type: 'authorization_code',
		}),
	});
	const tokenJson = (await tokenRes.json().catch(() => ({}))) as {
		access_token?: string;
		refresh_token?: string;
		expires_in?: number;
		scope?: string;
		error_description?: string;
	};
	if (!tokenRes.ok || !tokenJson.access_token) {
		throw new GoogleDriveError(400, tokenJson.error_description || 'Could not complete Google sign-in.');
	}

	const infoRes = await fetch(GOOGLE_USERINFO_ENDPOINT, {
		headers: { authorization: `Bearer ${tokenJson.access_token}` },
	});
	const infoJson = (await infoRes.json().catch(() => ({}))) as { email?: string };
	const email = infoJson.email?.toLowerCase();
	if (!email) throw new GoogleDriveError(400, 'Google did not return an email address.');

	const expiresAt = new Date(Date.now() + Math.max(60, (tokenJson.expires_in ?? 3600) - 60) * 1000);
	const [existing] = await sql()`SELECT refresh_token_enc FROM user_google_connections WHERE user_id = ${userId}`;
	const refreshEnc = tokenJson.refresh_token ? encryptToken(tokenJson.refresh_token) : (existing?.refresh_token_enc as string | undefined);
	if (!refreshEnc) throw new GoogleDriveError(400, 'Google did not grant offline access. Try reconnecting.');

	await sql()`
		INSERT INTO user_google_connections (user_id, google_email, access_token_enc, refresh_token_enc, expires_at, scope)
		VALUES (${userId}, ${email}, ${encryptToken(tokenJson.access_token)}, ${refreshEnc}, ${expiresAt}, ${tokenJson.scope ?? GOOGLE_DRIVE_SCOPE})
		ON CONFLICT (user_id) DO UPDATE SET
			google_email = EXCLUDED.google_email,
			access_token_enc = EXCLUDED.access_token_enc,
			refresh_token_enc = EXCLUDED.refresh_token_enc,
			expires_at = EXCLUDED.expires_at,
			scope = EXCLUDED.scope,
			updated_at = now()`;

	return { email };
}

export async function getGoogleConnectionInfo(userId: number): Promise<GoogleConnectionInfo> {
	const [row] = await sql()`SELECT google_email, connected_at FROM user_google_connections WHERE user_id = ${userId}`;
	return {
		configured: isGoogleDriveConfigured(),
		connected: Boolean(row),
		googleEmail: row ? (row.google_email as string) : null,
		connectedAt: row ? (row.connected_at instanceof Date ? row.connected_at.toISOString() : String(row.connected_at)) : null,
	};
}

export async function getValidGoogleAccessToken(userId: number): Promise<{ token: string; email: string; rootFolderId: string | null }> {
	const [row] = await sql()`SELECT * FROM user_google_connections WHERE user_id = ${userId}`;
	if (!row) throw new GoogleDriveError(400, 'Connect your Google account in Settings or the Files tab first.');

	const expiresAt = new Date(row.expires_at as string | Date).getTime();
	if (expiresAt > Date.now() + 60_000) {
		return {
			token: decryptToken(row.access_token_enc as string),
			email: row.google_email as string,
			rootFolderId: (row.drive_root_folder_id as string | null) ?? null,
		};
	}

	const clientId = process.env.GOOGLE_CLIENT_ID?.trim();
	const clientSecret = process.env.GOOGLE_CLIENT_SECRET?.trim();
	if (!clientId || !clientSecret) throw new GoogleDriveError(503, 'Google Drive OAuth is not configured.');

	const refreshRes = await fetch(GOOGLE_TOKEN_ENDPOINT, {
		method: 'POST',
		headers: { 'content-type': 'application/x-www-form-urlencoded' },
		body: new URLSearchParams({
			client_id: clientId,
			client_secret: clientSecret,
			refresh_token: decryptToken(row.refresh_token_enc as string),
			grant_type: 'refresh_token',
		}),
	});
	const refreshJson = (await refreshRes.json().catch(() => ({}))) as { access_token?: string; expires_in?: number };
	if (!refreshRes.ok || !refreshJson.access_token) {
		throw new GoogleDriveError(401, 'Your Google Drive session expired. Please reconnect your Google account.');
	}

	const nextExp = new Date(Date.now() + Math.max(60, (refreshJson.expires_in ?? 3600) - 60) * 1000);
	await sql()`
		UPDATE user_google_connections
		SET access_token_enc = ${encryptToken(refreshJson.access_token)}, expires_at = ${nextExp}, updated_at = now()
		WHERE user_id = ${userId}`;

	return {
		token: refreshJson.access_token,
		email: row.google_email as string,
		rootFolderId: (row.drive_root_folder_id as string | null) ?? null,
	};
}

async function ensureFolder(token: string, name: string, parentId?: string | null): Promise<string> {
	const safeName = name.replace(/'/g, "\\'");
	const qParts = [`name = '${safeName}'`, `mimeType = 'application/vnd.google-apps.folder'`, 'trashed = false'];
	if (parentId) qParts.push(`'${parentId}' in parents`);
	const searchRes = await fetch(`${GOOGLE_DRIVE_API}/files?q=${encodeURIComponent(qParts.join(' and '))}&fields=files(id,name)&pageSize=1`, {
		headers: { authorization: `Bearer ${token}` },
	});
	if (searchRes.ok) {
		const data = (await searchRes.json()) as { files?: { id: string }[] };
		if (data.files?.[0]?.id) return data.files[0].id;
	}
	const createRes = await fetch(`${GOOGLE_DRIVE_API}/files?fields=id`, {
		method: 'POST',
		headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' },
		body: JSON.stringify({
			name,
			mimeType: 'application/vnd.google-apps.folder',
			...(parentId ? { parents: [parentId] } : {}),
		}),
	});
	const created = (await createRes.json().catch(() => ({}))) as { id?: string; error?: { message?: string } };
	if (!createRes.ok || !created.id) {
		throw new GoogleDriveError(502, created.error?.message || 'Could not create project folder in Google Drive.');
	}
	return created.id;
}

async function ensureProjectFolder(userId: number, token: string, cachedRoot: string | null, projectKey: string, projectName: string): Promise<string> {
	let rootId = cachedRoot;
	if (!rootId) {
		rootId = await ensureFolder(token, 'Nomi Portal');
		await sql()`UPDATE user_google_connections SET drive_root_folder_id = ${rootId}, updated_at = now() WHERE user_id = ${userId}`;
	}
	return ensureFolder(token, `${projectKey} - ${projectName}`, rootId);
}

async function shareWithTeamDomain(token: string, fileId: string) {
	const domain = process.env.DESK_EMAIL_DOMAIN?.trim() || 'nomi.build';
	await fetch(`${GOOGLE_DRIVE_API}/files/${encodeURIComponent(fileId)}/permissions`, {
		method: 'POST',
		headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' },
		body: JSON.stringify({ type: 'domain', role: 'writer', domain }),
	}).catch(() => {});
}

const WORKSPACE_MIMES: Record<'gdoc' | 'gsheet' | 'gslide', string> = {
	gdoc: 'application/vnd.google-apps.document',
	gsheet: 'application/vnd.google-apps.spreadsheet',
	gslide: 'application/vnd.google-apps.presentation',
};

export async function createGoogleWorkspaceFile(opts: {
	userId: number;
	projectKey: string;
	projectName: string;
	title: string;
	kind: 'gdoc' | 'gsheet' | 'gslide';
	shareWithTeam?: boolean;
}): Promise<{ driveFileId: string; url: string; mimeType: string; fileKind: FileKind }> {
	const { token, rootFolderId } = await getValidGoogleAccessToken(opts.userId);
	const folderId = await ensureProjectFolder(opts.userId, token, rootFolderId, opts.projectKey, opts.projectName);
	const mimeType = WORKSPACE_MIMES[opts.kind];

	const res = await fetch(`${GOOGLE_DRIVE_API}/files?fields=id,name,webViewLink,mimeType`, {
		method: 'POST',
		headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' },
		body: JSON.stringify({ name: opts.title, mimeType, parents: [folderId] }),
	});
	const json = (await res.json().catch(() => ({}))) as { id?: string; webViewLink?: string; mimeType?: string; error?: { message?: string } };
	if (!res.ok || !json.id || !json.webViewLink) {
		throw new GoogleDriveError(502, json.error?.message || 'Google Drive refused creating the document.');
	}
	if (opts.shareWithTeam !== false) await shareWithTeamDomain(token, json.id);
	return { driveFileId: json.id, url: json.webViewLink, mimeType: json.mimeType ?? mimeType, fileKind: opts.kind };
}

export async function uploadBufferToDrive(opts: {
	userId: number;
	projectKey: string;
	projectName: string;
	filename: string;
	mimeType: string;
	bytes: Uint8Array;
	shareWithTeam?: boolean;
}): Promise<{ driveFileId: string; url: string; mimeType: string; sizeBytes: number }> {
	const { token, rootFolderId } = await getValidGoogleAccessToken(opts.userId);
	const folderId = await ensureProjectFolder(opts.userId, token, rootFolderId, opts.projectKey, opts.projectName);

	const boundary = `nomi_portal_${randomBytes(12).toString('hex')}`;
	const metaPart = Buffer.from(
		`--${boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n${JSON.stringify({
			name: opts.filename,
			parents: [folderId],
		})}\r\n--${boundary}\r\nContent-Type: ${opts.mimeType || 'application/octet-stream'}\r\n\r\n`,
		'utf8',
	);
	const closing = Buffer.from(`\r\n--${boundary}--`, 'utf8');
	const body = Buffer.concat([metaPart, Buffer.from(opts.bytes), closing]);

	const res = await fetch(`${GOOGLE_DRIVE_UPLOAD}/files?uploadType=multipart&fields=id,name,webViewLink,mimeType,size`, {
		method: 'POST',
		headers: {
			authorization: `Bearer ${token}`,
			'content-type': `multipart/related; boundary=${boundary}`,
		},
		body,
	});
	const json = (await res.json().catch(() => ({}))) as {
		id?: string;
		webViewLink?: string;
		mimeType?: string;
		size?: string;
		error?: { message?: string };
	};
	if (!res.ok || !json.id || !json.webViewLink) {
		throw new GoogleDriveError(502, json.error?.message || 'Could not upload file to Google Drive.');
	}
	if (opts.shareWithTeam !== false) await shareWithTeamDomain(token, json.id);
	return {
		driveFileId: json.id,
		url: json.webViewLink,
		mimeType: json.mimeType ?? opts.mimeType,
		sizeBytes: Number(json.size) || opts.bytes.byteLength,
	};
}

export async function trashDriveFile(userId: number, driveFileId: string): Promise<void> {
	const { token } = await getValidGoogleAccessToken(userId);
	const res = await fetch(`${GOOGLE_DRIVE_API}/files/${encodeURIComponent(driveFileId)}`, {
		method: 'PATCH',
		headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' },
		body: JSON.stringify({ trashed: true }),
	});
	if (!res.ok && res.status !== 404) {
		throw new GoogleDriveError(502, 'Could not move file to Google Drive trash.');
	}
}

export async function disconnectGoogleAccount(userId: number): Promise<void> {
	const [row] = await sql()`SELECT refresh_token_enc FROM user_google_connections WHERE user_id = ${userId}`;
	if (row?.refresh_token_enc) {
		try {
			const token = decryptToken(row.refresh_token_enc as string);
			await fetch(`${GOOGLE_REVOKE_ENDPOINT}?token=${encodeURIComponent(token)}`, { method: 'POST' }).catch(() => {});
		} catch {}
	}
	await sql()`DELETE FROM user_google_connections WHERE user_id = ${userId}`;
}
