import { describe, expect, it } from 'vitest';
import type { Routine, RoutineRun } from '$lib/adapters/api';
import { blankDraft, draftOf, inProgress, nextRunLabel, routineState, runSaid, scheduleLabel, weekdayOptions } from './routines';

const run = (extra: Partial<RoutineRun> = {}): RoutineRun => ({ id: 'r', trigger: 'schedule', status: 'done', summary: 'Two invoices are unpaid.', created_at: '2026-12-23T01:00:00Z', finished_at: '2026-12-23T01:01:00Z', ...extra });
const routine = (extra: Partial<Routine> = {}): Routine => ({
	id: 'a',
	session_id: 's',
	name: 'Unpaid invoices',
	instruction: 'List the invoices nobody paid yet.',
	agent: 'money',
	status: 'active',
	quiet: false,
	repeat: 'daily',
	weekday: null,
	month_day: null,
	date: null,
	time: '08:00',
	next_run_at: '2026-12-24T01:00:00Z',
	last_run: null,
	...extra,
});
const now = new Date('2026-12-23T02:00:00Z');

describe('when a routine runs', () => {
	it('is said in plain words', () => {
		expect(scheduleLabel(routine(), 'en')).toBe('Every day at 08:00');
		expect(scheduleLabel(routine({ repeat: 'weekdays' }), 'en')).toBe('Weekdays at 08:00');
		expect(scheduleLabel(routine({ repeat: 'weekly', weekday: 1 }), 'en')).toBe('Every Monday at 08:00');
		expect(scheduleLabel(routine({ repeat: 'monthly', month_day: 25 }), 'en')).toBe('Every month on day 25 at 08:00');
		expect(scheduleLabel(routine({ repeat: 'once', date: '2027-01-02' }), 'en')).toBe('Once, Sat 2 Jan 2027 at 08:00');
	});

	it('names the next run in the person’s zone, and nothing while paused', () => {
		expect(nextRunLabel(routine(), now, 'Asia/Jakarta', 'en')).toBe('Next tomorrow 08:00');
		expect(nextRunLabel(routine({ next_run_at: '2026-12-28T01:00:00Z' }), now, 'Asia/Jakarta', 'en')).toBe('Next Mon 28 Dec 08:00');
		expect(nextRunLabel(routine({ status: 'paused' }), now, 'Asia/Jakarta', 'en')).toBe('');
	});

	it('offers the week from Monday', () => {
		const days = weekdayOptions('en');
		expect([days[0], days[6]]).toEqual([
			{ value: '1', label: 'Monday' },
			{ value: '0', label: 'Sunday' },
		]);
	});
});

describe('how a routine is doing', () => {
	it('puts what needs the person first', () => {
		expect(routineState(routine({ last_run: run({ status: 'waiting' }) }))).toBe('waiting');
		expect(routineState(routine({ last_run: run({ status: 'queued' }) }))).toBe('running');
		expect(routineState(routine({ status: 'paused', last_run: run({ status: 'failed' }) }))).toBe('paused');
		expect(routineState(routine({ last_run: run({ status: 'failed' }) }))).toBe('failed');
		expect(routineState(routine({ last_run: run() }))).toBe('on');
	});

	it('knows when to look again', () => {
		expect(inProgress([routine({ last_run: run({ status: 'running' }) })])).toBe(true);
		expect(inProgress([routine({ last_run: run() })])).toBe(false);
	});

	it('says what a run without words came to', () => {
		expect(runSaid(run())).toBe('Two invoices are unpaid.');
		expect(runSaid(run({ status: 'quiet', summary: null }))).toBe('Nothing needed your attention');
		expect(runSaid(run({ status: 'waiting', summary: null }))).toBe('Waiting for your OK');
	});
});

describe('the form', () => {
	it('starts tomorrow morning, with the crew member who answers first', () => {
		expect(blankDraft(now, 'Asia/Jakarta')).toMatchObject({ id: '', agent: 'chitchat', repeat: 'daily', time: '08:00', date: '2026-12-24', quiet: false });
	});

	it('opens a routine as it was saved', () => {
		expect(draftOf(routine({ repeat: 'weekly', weekday: 5, quiet: true }), now, 'Asia/Jakarta')).toMatchObject({ id: 'a', name: 'Unpaid invoices', agent: 'money', repeat: 'weekly', weekday: '5', quiet: true });
	});
});
