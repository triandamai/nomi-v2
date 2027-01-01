import { error, json } from '@sveltejs/kit';
import type { User } from '$lib/domain/types';

export async function body(request: Request): Promise<Record<string, unknown>> {
	try {
		const b = await request.json();
		return b && typeof b === 'object' && !Array.isArray(b) ? b : {};
	} catch {
		error(400, { message: 'Send the change as JSON.' });
	}
}
export function idParam(v: string): number {
	const n = Number(v);
	if (!Number.isInteger(n) || n <= 0) error(404, { message: 'Not found.' });
	return n;
}
export const me = (locals: App.Locals) => (locals.user as User).memberId;
export const actorName = (locals: App.Locals) => (locals.user as User).name;
export function requireAdmin(locals: App.Locals) {
	if (locals.user?.role !== 'admin') error(403, { message: 'Only admins can do this.' });
}
export function requireWikiEditor(locals: App.Locals): User {
	const user = locals.user as User | null;
	if (!user?.canEditWiki) error(403, { message: 'Only founders, admins, or granted Wiki editors can edit.' });
	return user;
}
export function requireLearnEditor(locals: App.Locals): User {
	const user = locals.user as User | null;
	if (!user?.canEditWiki) error(403, { message: 'You can read Learn pages but not change them. Ask an admin for edit access.' });
	return user;
}
export function requireWikiManager(locals: App.Locals): User {
	const user = locals.user as User | null;
	if (!user || (user.role !== 'admin' && !user.isFounder)) {
		error(403, { message: 'Only founders or admins can manage Wiki edit access.' });
	}
	return user;
}
export const invalid = (errors: Record<string, string>) => json({ errors }, { status: 422 });
export const ok = (data: unknown = { ok: true }) => json(data);
