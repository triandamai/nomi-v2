import { randomBytes } from 'node:crypto';
import type { User } from '$lib/domain/types';
import { hashToken } from './auth';
import { sql } from './db';
import { userRow } from './repo';

export const AGENT_TOKEN_PREFIX = 'npt_';
const PREFIX_SHOWN = 10;

export type AgentToken = {
	id: number;
	name: string;
	tokenPrefix: string;
	lastUsedAt: string | null;
	createdAt: string;
};

type Row = Record<string, any>;
const ts = (v: unknown) => (v instanceof Date ? v.toISOString() : (v as string));
const mapToken = (r: Row): AgentToken => ({
	id: r.id,
	name: r.name,
	tokenPrefix: r.token_prefix,
	lastUsedAt: r.last_used_at ? ts(r.last_used_at) : null,
	createdAt: ts(r.created_at),
});

export function isAgentApiPath(pathname: string): boolean {
	if (/^\/api\/sora-labs\/auth\/login\/?$/.test(pathname)) return false;
	return /^\/api\/(mcp|agent-tasks(\/[a-z-]+)?|sora-labs(\/.*)?)\/?$/.test(pathname);
}

export function agentBearer(request: Request): string | null {
	const header = request.headers.get('authorization')?.trim() ?? '';
	if (!header.toLowerCase().startsWith('bearer ')) return null;
	const raw = header.slice(7).trim();
	return raw.startsWith(AGENT_TOKEN_PREFIX) && raw.length > AGENT_TOKEN_PREFIX.length + 20 ? raw : null;
}

export async function createAgentToken(userId: number, memberId: number | null, name: string): Promise<{ token: AgentToken; raw: string }> {
	const raw = AGENT_TOKEN_PREFIX + randomBytes(24).toString('base64url');
	const [r] = await sql()`
		INSERT INTO agent_tokens (user_id, member_id, name, token_prefix, token_hash)
		VALUES (${userId}, ${memberId}, ${name.trim().slice(0, 80)}, ${raw.slice(0, PREFIX_SHOWN)}, ${hashToken(raw)})
		RETURNING *`;
	return { token: mapToken(r), raw };
}

export async function listAgentTokens(userId: number): Promise<AgentToken[]> {
	const rows = await sql()`SELECT * FROM agent_tokens WHERE user_id = ${userId} AND revoked_at IS NULL ORDER BY created_at DESC`;
	return rows.map(mapToken);
}

export async function revokeAgentToken(id: number, userId: number): Promise<boolean> {
	const res = await sql()`UPDATE agent_tokens SET revoked_at = now() WHERE id = ${id} AND user_id = ${userId} AND revoked_at IS NULL`;
	return res.count > 0;
}

export async function userForAgentToken(raw: string): Promise<{ user: User; tokenId: number; tokenName: string } | null> {
	const [r] = await sql()`
		SELECT u.*, m.is_founder, m.can_edit_wiki AS member_can_edit_wiki, t.id AS token_id, t.name AS token_name
		FROM agent_tokens t
		JOIN users u ON u.id = t.user_id
		LEFT JOIN members m ON m.id = u.member_id
		WHERE t.token_hash = ${hashToken(raw)} AND t.revoked_at IS NULL AND NOT u.disabled`;
	if (!r) return null;
	void sql()`UPDATE agent_tokens SET last_used_at = now() WHERE id = ${r.token_id}`.catch(() => {});
	return { tokenId: r.token_id, tokenName: r.token_name, user: userRow(r) };
}
