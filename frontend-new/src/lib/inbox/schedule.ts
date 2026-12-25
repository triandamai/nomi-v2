import type { Routine, RoutineRunStatus, ScheduleEntry } from '$lib/adapters/api';
import { dayKey } from '$lib/chat/dates';
import { m } from '$lib/paraglide/messages';
import { nextRunLabel, routineState } from './routines';

export type ScheduleView = 'day' | 'week' | 'month';
export type WorkState = 'planned' | Exclude<RoutineRunStatus, 'queued'>;
export type CrewRow = { agent: string; routines: Routine[]; days: Map<string, ScheduleEntry[]> };
export type CrewStatus = { state: 'waiting' | 'running' | 'on' | 'paused'; text: string };

const DAY = 24 * 60 * 60_000;
const YEARS_AWAY = 5;
export const VIEWS: ScheduleView[] = ['day', 'week', 'month'];

const at = (day: string) => new Date(`${day}T00:00:00Z`);
const written = (date: Date) => date.toISOString().slice(0, 10);
export const addDays = (day: string, days: number) => written(new Date(at(day).getTime() + days * DAY));
const mondayOf = (day: string) => addDays(day, -((at(day).getUTCDay() + 6) % 7));
const sevenFrom = (monday: string) => Array.from({ length: 7 }, (_, index) => addDays(monday, index));

export const weekOf = (day: string) => sevenFrom(mondayOf(day));
export const inSameMonth = (one: string, other: string) => one.slice(0, 7) === other.slice(0, 7);

export function monthWeeks(day: string): string[][] {
	const weeks: string[][] = [];
	for (let monday = mondayOf(`${day.slice(0, 7)}-01`); !weeks.length || inSameMonth(monday, day); monday = addDays(monday, 7)) weeks.push(sevenFrom(monday));
	return weeks;
}

export function rangeOf(view: ScheduleView, day: string): { from: string; to: string } {
	const days = view === 'month' ? monthWeeks(day).flat() : weekOf(day);
	return { from: days[0], to: days[days.length - 1] };
}

export function stepDate(view: ScheduleView, day: string, direction: 1 | -1): string {
	if (view !== 'month') return addDays(day, direction * (view === 'week' ? 7 : 1));
	const date = at(day);
	return written(new Date(Date.UTC(date.getUTCFullYear(), date.getUTCMonth() + direction, 1)));
}

const intlLocale = (language: string) => (language === 'id' ? 'id-ID' : 'en-GB');

function named(day: string, language: string, order: ('weekday' | 'day' | 'month' | 'year')[], length: 'short' | 'long' = 'long'): string {
	const options = { weekday: length, day: 'numeric', month: length, year: 'numeric' } as const;
	const parts = new Intl.DateTimeFormat(intlLocale(language), { ...options, timeZone: 'UTC' }).formatToParts(at(day));
	return order.map((type) => parts.find((part) => part.type === type)?.value ?? '').join(' ');
}

export const weekdayShort = (day: string, language: string) => named(day, language, ['weekday'], 'short');
export const dayNumber = (day: string) => String(at(day).getUTCDate());
export const dayName = (day: string, language: string) => named(day, language, ['weekday', 'day', 'month']);

export const monthName = (day: string, language: string) => named(day, language, ['month', 'year']);

export function rangeLabel(view: ScheduleView, day: string, language: string): string {
	if (view === 'month') return monthName(day, language);
	if (view === 'day') return dayName(day, language);
	const { from, to } = rangeOf('week', day);
	return m.schedule_range({ from: named(from, language, inSameMonth(from, to) ? ['day'] : ['day', 'month']), to: named(to, language, ['day', 'month', 'year']) });
}

export const readView = (asked: string | null): ScheduleView => VIEWS.find((view) => view === asked) ?? 'week';

export function readDate(asked: string | null, today: string): string {
	if (!asked || !/^\d{4}-\d{2}-\d{2}$/.test(asked)) return today;
	const date = at(asked);
	const isReal = !Number.isNaN(date.getTime()) && written(date) === asked;
	return isReal && Math.abs(Number(asked.slice(0, 4)) - Number(today.slice(0, 4))) <= YEARS_AWAY ? asked : today;
}

export function entriesByDay(entries: ScheduleEntry[], timeZone: string | undefined): Map<string, ScheduleEntry[]> {
	const days = new Map<string, ScheduleEntry[]>();
	for (const entry of entries) {
		const day = dayKey(entry.at, timeZone);
		days.set(day, [...(days.get(day) ?? []), entry]);
	}
	return days;
}

export function crewWork(crew: string[], routines: Routine[], entries: ScheduleEntry[], timeZone: string | undefined): CrewRow[] {
	const working = new Set([...routines, ...entries].map((work) => work.agent));
	const order = [...crew.filter((agent) => working.has(agent)), ...[...working].filter((agent) => !crew.includes(agent))];
	return order.map((agent) => ({
		agent,
		routines: routines.filter((routine) => routine.agent === agent),
		days: entriesByDay(entries.filter((entry) => entry.agent === agent), timeZone),
	}));
}

export const timeOf = (moment: string, timeZone: string | undefined) => new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit', timeZone: timeZone ?? 'UTC' }).format(new Date(moment));

export function entryState(entry: ScheduleEntry): WorkState {
	if (!entry.run) return 'planned';
	return entry.run.status === 'queued' ? 'running' : entry.run.status;
}

export function crewStatus(routines: Routine[], now: Date, timeZone: string | undefined, language: string): CrewStatus {
	const states = routines.map(routineState);
	if (states.includes('waiting')) return { state: 'waiting', text: m.routine_needs_ok() };
	if (states.includes('running')) return { state: 'running', text: m.crew_working_now() };
	const [next] = routines.filter((routine) => routine.status === 'active').sort((a, b) => Date.parse(a.next_run_at) - Date.parse(b.next_run_at));
	if (next) return { state: 'on', text: nextRunLabel(next, now, timeZone, language) };
	return { state: 'paused', text: routines.length ? m.routine_filter_paused() : m.schedule_nothing() };
}
