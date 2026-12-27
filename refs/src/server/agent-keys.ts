import type { Person, Problem } from './accounts';
import { sql } from './db';
import { hashToken, newToken } from './secrets';

const LONGEST_NAME = 60;
const PREFIX = 'refs_';
const SHOWN = PREFIX.length + 4;

export type AgentKey = { id: number; name: string; start: string; madeBy: string; canAdd: boolean; canFill: boolean; uses: number; lastUsedAt: Date | null; off: boolean };

export type Agent = { keyId: number; canAdd: boolean; canFill: boolean };

export async function makeKey(given: string, person: Person, canAdd: boolean, canFill = false): Promise<{ key: string } | Problem> {
	const name = given.trim();
	if (!name) return { problem: 'Give the key a name, such as Claude Code.' };
	if (name.length > LONGEST_NAME) return { problem: `Use at most ${LONGEST_NAME} characters.` };
	if (canFill && person.role !== 'admin') return { problem: 'Only an admin can make a key that fills the library.' };
	const key = `${PREFIX}${newToken()}`;
	await sql()`INSERT INTO agent_keys ${sql()({ name, key_hash: hashToken(key), key_start: key.slice(0, SHOWN), created_by: person.id, can_add: canAdd, can_fill: canFill })}`;
	return { key };
}

const canManage = (person: Person) => (person.role === 'admin' ? sql()`true` : sql()`created_by = ${person.id}`);

export async function listKeys(person: Person): Promise<AgentKey[]> {
	return [
		...(await sql()<AgentKey[]>`
			SELECT agent_keys.id, agent_keys.name, key_start AS start, people.name AS "madeBy", can_add AS "canAdd", can_fill AS "canFill", uses::float8 AS uses, last_used_at AS "lastUsedAt",
				revoked_at IS NOT NULL AS off
			FROM agent_keys JOIN people ON people.id = created_by WHERE ${canManage(person)}
			ORDER BY off, agent_keys.created_at DESC, agent_keys.id DESC`),
	];
}

export async function turnOffKey(id: number, person: Person): Promise<void> {
	await sql()`UPDATE agent_keys SET revoked_at = now() WHERE id = ${id} AND revoked_at IS NULL AND ${canManage(person)}`;
}

export const NEEDS_KEY = 'Send a working key from the People page: Authorization: Bearer refs_…';

export async function agentFrom({ headers }: Request): Promise<Agent | null> {
	const [, key] = headers.get('authorization')?.match(/^Bearer (\S+)$/i) ?? [];
	return key ? recordKeyUse(key) : null;
}

export async function recordKeyUse(key: string): Promise<Agent | null> {
	const [agent] = await sql()<Agent[]>`
		UPDATE agent_keys SET uses = uses + 1, last_used_at = now() FROM people
		WHERE key_hash = ${hashToken(key)} AND revoked_at IS NULL AND people.id = created_by AND NOT people.disabled
		RETURNING agent_keys.id AS "keyId", can_add AS "canAdd", can_fill AND people.role = 'admin' AS "canFill"`;
	return agent ?? null;
}
