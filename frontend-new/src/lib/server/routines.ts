import type { OpenedRoutine, RoutineList, RoutineSchedule } from '$lib/adapters/api';
import type { ApiEvent } from './api';
import { call, read } from './inbox';

const at = (id: string) => `/api/routines/${encodeURIComponent(id)}`;

export type RoutineAct = 'pause' | 'resume' | 'test';
export type Refusal = { status: number; field?: string; error?: string };
export type Asked = { ok: true } | ({ ok: false } & Refusal);

export const loadRoutines = (event: ApiEvent) => read<RoutineList>(event, '/api/routines');
export const loadSchedule = (event: ApiEvent, { from, to }: { from: string; to: string }) => read<RoutineSchedule>(event, `/api/routines/schedule?from=${from}&to=${to}`);
export const openRoutine = (event: ApiEvent, id: string) => read<OpenedRoutine>(event, at(id));

async function ask(event: ApiEvent, path: string, method: string, body?: unknown): Promise<Asked> {
	const response = await call(event, path, { method, ...(body !== undefined && { body: JSON.stringify(body) }) });
	if (response.ok) return { ok: true };
	const said = (await response.json().catch(() => ({}))) as { field?: string; error?: string };
	return { ok: false, status: response.status, field: said.field, error: said.error };
}

export const saveRoutine = (event: ApiEvent, id: string, routine: Record<string, unknown>) => (id ? ask(event, at(id), 'PUT', routine) : ask(event, '/api/routines', 'POST', routine));
export const actOnRoutine = (event: ApiEvent, id: string, act: RoutineAct) => ask(event, `${at(id)}/${act}`, 'POST');
export const deleteRoutine = (event: ApiEvent, id: string) => ask(event, at(id), 'DELETE');
