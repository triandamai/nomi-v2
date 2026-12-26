import { deserialize } from '$app/forms';
import { m } from '$lib/paraglide/messages';

export type Problem = { field?: string; message: string; ended?: boolean };
export type Sent = { challengeId: string; email: string; minutes: number };
export type SettingsAnswer =
	| { ok: true; data: Record<string, unknown> }
	| { ok: false; left?: true; problem?: Problem; soleOwner?: { id: string; name: string }[] };

export async function settingsAction(path: string, name: string, fields: Record<string, string> = {}): Promise<SettingsAnswer> {
	const body = new FormData();
	for (const [key, value] of Object.entries(fields)) body.set(key, value);
	const response = await fetch(`${path}?/${name}`, { method: 'POST', body, headers: { 'x-sveltekit-action': 'true' } }).catch(() => null);
	const result = response ? await response.text().then(deserialize).catch(() => null) : null;
	if (result?.type === 'success') return { ok: true, data: result.data ?? {} };
	if (result?.type === 'redirect') {
		location.assign(result.location);
		return { ok: false, left: true };
	}
	if (result?.type === 'failure') {
		const said = (result.data ?? {}) as Partial<Problem> & { soleOwner?: { id: string; name: string }[] };
		return { ok: false, soleOwner: said.soleOwner, problem: said.message ? { field: said.field, message: said.message, ended: said.ended } : undefined };
	}
	return { ok: false, problem: { message: m.action_failed() } };
}
