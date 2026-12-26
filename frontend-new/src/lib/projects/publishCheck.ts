export type CheckItem = { id: 'tables_locked' | 'no_secret_in_code' | 'private_pages'; ok: boolean; detail: string | null };
export type DataTable = { name: string; rows: number; suggested: boolean; cannot: 'accounts' | 'too_many' | null; needs: string[] };
export type PublishCheck = { ready: boolean; items: CheckItem[]; data: { first_publish: boolean; tables: DataTable[] }; example_pictures?: number };
export type PublishAnswer = { started: true } | { notSafe: PublishCheck; fixing: boolean } | { refused: string };

export async function loadCheck(project: string): Promise<PublishCheck | null> {
	const response = await fetch(`/projects/${project}/deploy/check`).catch(() => null);
	return response?.ok ? ((await response.json()) as PublishCheck) : null;
}

export async function publishWith(project: string, tables: string[]): Promise<PublishAnswer> {
	const response = await fetch(`/projects/${project}/deploy`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ data_tables: tables }) }).catch(() => null);
	if (response?.ok) return { started: true };
	const body = (await response?.json().catch(() => null)) as { error?: string; check?: PublishCheck; fixing?: boolean } | null;
	return body?.check ? { notSafe: body.check, fixing: Boolean(body.fixing) } : { refused: body?.error ?? '' };
}

export function withTable(chosen: string[], name: string, on: boolean, tables: DataTable[]): string[] {
	const needs = (one: string) => tables.find((table) => table.name === one)?.needs ?? [];
	const next = on ? [...chosen, name, ...needs(name)] : chosen.filter((one) => one !== name && !needs(one).includes(name));
	return tables.map((table) => table.name).filter((one) => next.includes(one));
}
