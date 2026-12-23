import type postgres from 'postgres';
import { sql } from './db';
import { askPortal, usesPortal, type Portal, type SignInRefusal } from './portal';
import { hashPassword, hashToken, isPassword, newToken, sameSecret } from './secrets';

const SESSION_DAYS = 30;
const INVITE_DAYS = 7;
const SHORTEST_PASSWORD = 10;
const LONGEST_PASSWORD = 200;
const SHORTEST_SETUP_TOKEN = 12;
const FIRST_ACCOUNT_LOCK = 727_002;
const ACCOUNT_OFF = 'This account is turned off. Ask an admin.';

export type Person = { id: number; email: string; name: string; role: 'admin' | 'member' };
export type PersonRow = Person & { disabled: boolean };
export type Problem = { problem: string };

const teamDomain = () => (process.env.REFS_EMAIL_DOMAIN || 'nomi.build').toLowerCase();
const cleanEmail = (email: string) => email.trim().toLowerCase();

function emailProblem(email: string): string | null {
	const [name, domain, ...rest] = email.split('@');
	return name && domain === teamDomain() && !rest.length && !/\s/.test(name) ? null : `Use your @${teamDomain()} address.`;
}

function newAccountProblem(name: string, password: string): string | null {
	if (!name.trim()) return 'Enter your name.';
	if (password.length < SHORTEST_PASSWORD) return `Use at least ${SHORTEST_PASSWORD} characters.`;
	return password.length > LONGEST_PASSWORD ? `Use at most ${LONGEST_PASSWORD} characters.` : null;
}

export async function needsSetup(): Promise<boolean> {
	return !usesPortal() && (await sql()`SELECT 1 FROM people LIMIT 1`).length === 0;
}

function isSetupToken(given: string): boolean {
	const expected = process.env.REFS_SETUP_TOKEN ?? '';
	return expected.length >= SHORTEST_SETUP_TOKEN && sameSecret(given, expected);
}

async function addPerson(db: postgres.TransactionSql, row: { email: string; name: string; password_hash: string; role: Person['role'] }): Promise<Person | null> {
	const [person] = await db<Person[]>`INSERT INTO people ${db(row)} ON CONFLICT (email) DO NOTHING RETURNING id, email, name, role`;
	return person ?? null;
}

export async function setUp(first: { email: string; name: string; password: string; token: string }): Promise<{ person: Person } | Problem> {
	const done = { problem: 'Setup is already done. Sign in instead.' };
	if (!(await needsSetup())) return done;
	if (!isSetupToken(first.token)) return { problem: 'The setup token is wrong.' };
	const email = cleanEmail(first.email);
	const problem = emailProblem(email) ?? newAccountProblem(first.name, first.password);
	if (problem) return { problem };
	const password_hash = await hashPassword(first.password);
	return sql().begin(async (tx) => {
		await tx`SELECT pg_advisory_xact_lock(${FIRST_ACCOUNT_LOCK})`;
		if ((await tx`SELECT 1 FROM people LIMIT 1`).length) return done;
		const person = await addPerson(tx, { email, name: first.name.trim(), password_hash, role: 'admin' });
		return person ? { person } : done;
	});
}

const unknownPersonHash = hashPassword(newToken());

export async function signIn(email: string, password: string): Promise<{ person: Person } | SignInRefusal> {
	const [row] = await sql()<(PersonRow & { password_hash: string })[]>`SELECT id, email, name, role, disabled, password_hash FROM people WHERE email = ${cleanEmail(email)}`;
	const matches = await isPassword(password.slice(0, LONGEST_PASSWORD), row?.password_hash ?? (await unknownPersonHash));
	if (!row || !matches) return { problem: 'That email and password don’t match.', isWrongPassword: true };
	if (row.disabled) return { problem: ACCOUNT_OFF, isWrongPassword: false };
	return { person: { id: row.id, email: row.email, name: row.name, role: row.role } };
}

export async function signInWithPortal(portal: Portal, address: string, password: string): Promise<{ person: Person } | SignInRefusal> {
	const answer = await askPortal(portal, cleanEmail(address), password);
	if ('problem' in answer) return answer;
	const { email, name, role } = answer.person;
	const problem = emailProblem(email);
	if (problem) return { problem, isWrongPassword: false };
	const password_hash = await hashPassword(newToken());
	const [{ disabled, ...person }] = await sql()<PersonRow[]>`
		INSERT INTO people ${sql()({ email, name, role, password_hash })}
		ON CONFLICT (email) DO UPDATE SET role = excluded.role RETURNING id, email, name, role, disabled`;
	return disabled ? { problem: ACCOUNT_OFF, isWrongPassword: false } : { person };
}

export async function startSession(personId: number, days = SESSION_DAYS): Promise<{ token: string; expiresAt: Date }> {
	const token = newToken();
	const expiresAt = new Date(Date.now() + days * 86_400_000);
	await sql()`DELETE FROM sessions WHERE expires_at < now()`;
	await sql()`INSERT INTO sessions (token_hash, person_id, expires_at) VALUES (${hashToken(token)}, ${personId}, ${expiresAt})`;
	return { token, expiresAt };
}

export async function personForSession(token: string): Promise<Person | null> {
	const [person] = await sql()<Person[]>`
		SELECT people.id, email, name, role FROM sessions JOIN people ON people.id = person_id
		WHERE token_hash = ${hashToken(token)} AND expires_at > now() AND NOT disabled`;
	return person ?? null;
}

export async function endSession(token: string): Promise<void> {
	await sql()`DELETE FROM sessions WHERE token_hash = ${hashToken(token)}`;
}

export async function listPeople(): Promise<PersonRow[]> {
	return [...(await sql()<PersonRow[]>`SELECT id, email, name, role, disabled FROM people ORDER BY name, id`)];
}

export async function invite(address: string, invitedBy: number): Promise<{ email: string; token: string } | Problem> {
	if (usesPortal()) return { problem: 'Everyone on the team signs in with their Portal account.' };
	const email = cleanEmail(address);
	const problem = emailProblem(email);
	if (problem) return { problem };
	if ((await sql()`SELECT 1 FROM people WHERE email = ${email}`).length) return { problem: `${email} already has an account.` };
	const token = newToken();
	const expiresAt = new Date(Date.now() + INVITE_DAYS * 86_400_000);
	await sql().begin(async (tx) => {
		await tx`DELETE FROM invites WHERE email = ${email} AND used_at IS NULL`;
		await tx`INSERT INTO invites (token_hash, email, created_by, expires_at) VALUES (${hashToken(token)}, ${email}, ${invitedBy}, ${expiresAt})`;
	});
	return { email, token };
}

export async function invitedEmail(token: string): Promise<string | null> {
	if (usesPortal()) return null;
	const [row] = await sql()<{ email: string }[]>`SELECT email FROM invites WHERE token_hash = ${hashToken(token)} AND used_at IS NULL AND expires_at > now()`;
	return row?.email ?? null;
}

export async function join(token: string, { name, password }: { name: string; password: string }): Promise<{ person: Person } | Problem> {
	if (usesPortal()) return { problem: 'Sign in with your Portal account instead.' };
	const problem = newAccountProblem(name, password);
	if (problem) return { problem };
	const password_hash = await hashPassword(password);
	return sql().begin(async (tx) => {
		const [used] = await tx<{ email: string }[]>`
			UPDATE invites SET used_at = now() WHERE token_hash = ${hashToken(token)} AND used_at IS NULL AND expires_at > now() RETURNING email`;
		const person = used && (await addPerson(tx, { email: used.email, name: name.trim(), password_hash, role: 'member' }));
		return person ? { person } : { problem: 'This invite is used or too old. Ask for a new one.' };
	});
}

export async function setDisabled(personId: number, disabled: boolean, changedBy: number): Promise<void> {
	if (personId === changedBy) return;
	await sql().begin(async (tx) => {
		await tx`UPDATE people SET disabled = ${disabled} WHERE id = ${personId}`;
		if (!disabled) return;
		await tx`DELETE FROM sessions WHERE person_id = ${personId}`;
		await tx`UPDATE agent_keys SET revoked_at = now() WHERE created_by = ${personId} AND revoked_at IS NULL`;
	});
}
