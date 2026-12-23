import { fail } from '@sveltejs/kit';
import type { InboxRequests } from '$lib/adapters/api';
import { dayKey } from '$lib/chat/dates';
import { rangeOf, readDate, readView } from '$lib/inbox/schedule';
import { m } from '$lib/paraglide/messages';
import { read } from '$lib/server/inbox';
import * as routines from '$lib/server/routines';
import type { Asked, Refusal, RoutineAct } from '$lib/server/routines';
import type { Actions, PageServerLoad, RequestEvent } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('app:shell', 'app:routines');
	const asked = event.url.searchParams;
	const open = asked.get('open');
	const now = new Date().toISOString();
	const [list, opened, requests] = await Promise.all([routines.loadRoutines(event), open ? routines.openRoutine(event, open) : null, read<InboxRequests>(event, '/api/inbox/requests')]);
	const today = dayKey(now, list?.timezone);
	const view = readView(asked.get('view'));
	const date = readDate(asked.get('date'), today);
	const schedule = list && (await routines.loadSchedule(event, rangeOf(view, date)));
	return { v4: true, now, list, schedule, opened, requests, today, view, date, crewOpened: asked.get('crew') };
};

const REQUIRED: Record<string, () => string> = {
	name: m.routine_need_name,
	instruction: m.routine_need_what,
	agent: m.routine_need_agent,
	time: m.routine_need_time,
	weekday: m.routine_need_day,
	month_day: m.routine_need_day,
	date: m.routine_need_date,
};

function whatWentWrong({ status, field, error }: Refusal): string {
	if (error === 'too_long') return m.routine_too_long();
	if (error === 'past') return m.routine_past();
	if (field && REQUIRED[field]) return REQUIRED[field]();
	if (status === 404) return m.routine_gone();
	return status === 409 ? m.routine_busy() : m.routine_failed();
}

const answered = (asked: Asked) => (asked.ok ? { done: true } : fail(asked.status, { message: whatWentWrong(asked), field: asked.field }));

const text = (form: FormData, name: string) => String(form.get(name) ?? '').trim();
const day = (form: FormData, name: string) => (text(form, name) ? Number(text(form, name)) : undefined);
const act = (name: RoutineAct) => async (event: RequestEvent) => answered(await routines.actOnRoutine(event, text(await event.request.formData(), 'id'), name));

export const actions: Actions = {
	save: async (event) => {
		const form = await event.request.formData();
		const routine = {
			name: text(form, 'name'),
			instruction: text(form, 'instruction'),
			agent: text(form, 'agent'),
			repeat: text(form, 'repeat'),
			time: text(form, 'time').slice(0, 5),
			weekday: day(form, 'weekday'),
			month_day: day(form, 'monthDay'),
			date: text(form, 'date') || undefined,
			quiet: form.get('quiet') === 'true',
			timezone: text(form, 'timezone') || undefined,
		};
		return answered(await routines.saveRoutine(event, text(form, 'id'), routine));
	},
	pause: act('pause'),
	resume: act('resume'),
	test: act('test'),
	delete: async (event) => answered(await routines.deleteRoutine(event, text(await event.request.formData(), 'id'))),
};
