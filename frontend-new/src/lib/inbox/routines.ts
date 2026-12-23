import type { Routine, RoutineRepeat, RoutineRun } from '$lib/adapters/api';
import { dayKey } from '$lib/chat/dates';
import { m } from '$lib/paraglide/messages';
import { dueLabel } from './feed';

export type RoutineState = 'on' | 'paused' | 'running' | 'waiting' | 'failed';
export type RoutineDraft = { id: string; name: string; instruction: string; agent: string; repeat: RoutineRepeat; weekday: string; monthDay: string; date: string; time: string; quiet: boolean };

const DAY = 24 * 60 * 60_000;
const SUNDAY = Date.UTC(2026, 0, 4);
const WEEK_FROM_MONDAY = [1, 2, 3, 4, 5, 6, 0];
export const REPEATS: RoutineRepeat[] = ['once', 'daily', 'weekdays', 'weekly', 'monthly'];

const intlLocale = (language: string) => (language === 'id' ? 'id-ID' : 'en-GB');
const weekdayName = (day: number, language: string) => new Intl.DateTimeFormat(intlLocale(language), { weekday: 'long', timeZone: 'UTC' }).format(new Date(SUNDAY + day * DAY));

export const weekdayOptions = (language: string) => WEEK_FROM_MONDAY.map((day) => ({ value: String(day), label: weekdayName(day, language) }));
export const monthDayOptions = () => Array.from({ length: 31 }, (_, index) => ({ value: String(index + 1), label: String(index + 1) }));

function plainDate(date: string, language: string): string {
	const parts = new Intl.DateTimeFormat(intlLocale(language), { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' }).formatToParts(new Date(`${date}T00:00:00Z`));
	return ['weekday', 'day', 'month', 'year'].map((type) => parts.find((part) => part.type === type)?.value ?? '').join(' ');
}

export function scheduleLabel(routine: Routine, language: string): string {
	const { time } = routine;
	switch (routine.repeat) {
		case 'once':
			return m.routine_when_once({ date: plainDate(routine.date ?? '', language), time });
		case 'daily':
			return m.routine_when_daily({ time });
		case 'weekdays':
			return m.routine_when_weekdays({ time });
		case 'weekly':
			return m.routine_when_weekly({ day: weekdayName(routine.weekday ?? 1, language), time });
		case 'monthly':
			return m.routine_when_monthly({ day: routine.month_day ?? 1, time });
	}
}

export function nextRunLabel(routine: Routine, now: Date, timeZone: string | undefined, language: string): string {
	if (routine.status === 'paused') return '';
	const when = dueLabel({ at: routine.next_run_at }, now, timeZone, language);
	const isNamedDay = dayKey(routine.next_run_at, timeZone) <= dayKey(new Date(now.getTime() + DAY), timeZone);
	return m.routine_next({ when: isNamedDay ? when.charAt(0).toLocaleLowerCase(language) + when.slice(1) : when });
}

export function routineState(routine: Routine): RoutineState {
	const last = routine.last_run?.status;
	if (last === 'waiting') return 'waiting';
	if (last === 'queued' || last === 'running') return 'running';
	if (routine.status === 'paused') return 'paused';
	return last === 'failed' ? 'failed' : 'on';
}

export const inProgress = (routines: Routine[]) => routines.some((routine) => routineState(routine) === 'running');

const SAID_WITHOUT_WORDS: Record<RoutineRun['status'], () => string> = {
	queued: m.routine_run_queued,
	running: m.routine_run_running,
	waiting: m.routine_run_waiting,
	done: m.routine_run_done,
	quiet: m.routine_run_quiet,
	failed: m.routine_run_failed,
	stopped: m.routine_run_stopped,
};

export const runSaid = (run: RoutineRun): string => run.summary || SAID_WITHOUT_WORDS[run.status]();

export const blankDraft = (now: Date, timeZone: string | undefined): RoutineDraft => ({
	id: '',
	name: '',
	instruction: '',
	agent: 'chitchat',
	repeat: 'daily',
	weekday: '1',
	monthDay: '1',
	date: dayKey(new Date(now.getTime() + DAY), timeZone),
	time: '08:00',
	quiet: false,
});

export function draftOf(routine: Routine, now: Date, timeZone: string | undefined): RoutineDraft {
	const blank = blankDraft(now, timeZone);
	return {
		id: routine.id,
		name: routine.name,
		instruction: routine.instruction,
		agent: routine.agent,
		repeat: routine.repeat,
		weekday: String(routine.weekday ?? blank.weekday),
		monthDay: String(routine.month_day ?? blank.monthDay),
		date: routine.date ?? blank.date,
		time: routine.time,
		quiet: routine.quiet,
	};
}
