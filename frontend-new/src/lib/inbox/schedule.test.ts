import { describe, expect, it } from 'vitest';
import type { Routine, ScheduleEntry } from '$lib/adapters/api';
import { crewStatus, crewWork, entriesByDay, entryState, monthWeeks, rangeLabel, rangeOf, readDate, readView, stepDate, timeOf, weekOf } from './schedule';

const zone = 'Asia/Jakarta';
const now = new Date('2026-12-23T02:00:00Z');
const entry = (at: string, extra: Partial<ScheduleEntry> = {}): ScheduleEntry => ({ routine_id: 'a', name: 'Unpaid invoices', agent: 'money', at, run: null, ...extra });
const ran = (status: 'done' | 'waiting' | 'running' | 'failed') => ({ id: 'r', trigger: 'schedule' as const, status, summary: null, created_at: '2026-12-23T01:00:00Z', finished_at: null });
const routine = (extra: Partial<Routine> = {}): Routine => ({
	id: 'a', session_id: 's', name: 'Unpaid invoices', instruction: 'List them.', agent: 'money', status: 'active', quiet: false, repeat: 'daily',
	weekday: null, month_day: null, date: null, time: '08:00', next_run_at: '2026-12-24T01:00:00Z', last_run: null, ...extra,
});

describe('which days are shown', () => {
	it('is a week from Monday, a day, or whole weeks around a month', () => {
		expect(weekOf('2026-12-23')).toEqual(['2026-12-21', '2026-12-22', '2026-12-23', '2026-12-24', '2026-12-25', '2026-12-26', '2026-12-27']);
		expect(weekOf('2026-12-27')[0]).toBe('2026-12-21');
		expect(rangeOf('week', '2026-12-23')).toEqual({ from: '2026-12-21', to: '2026-12-27' });
		expect(rangeOf('month', '2026-12-23')).toEqual({ from: '2026-11-30', to: '2027-01-03' });
		expect(monthWeeks('2026-12-23')).toHaveLength(5);
		expect(rangeOf('day', '2026-12-23')).toEqual({ from: '2026-12-21', to: '2026-12-27' });
	});

	it('moves by what is shown, without skipping a short month', () => {
		expect(stepDate('week', '2026-12-28', 1)).toBe('2027-01-04');
		expect(stepDate('day', '2026-12-31', 1)).toBe('2027-01-01');
		expect(stepDate('month', '2026-01-31', 1)).toBe('2026-02-01');
		expect(stepDate('month', '2026-01-31', -1)).toBe('2025-12-01');
	});

	it('is named in the person’s words', () => {
		expect(rangeLabel('week', '2026-12-23', 'en')).toBe('21 to 27 December 2026');
		expect(rangeLabel('week', '2026-12-30', 'en')).toBe('28 December to 3 January 2027');
		expect(rangeLabel('month', '2026-12-23', 'en')).toBe('December 2026');
		expect(rangeLabel('month', '2026-12-23', 'id')).toBe('Desember 2026');
		expect(rangeLabel('day', '2026-12-23', 'en')).toBe('Wednesday 23 December');
	});

	it('ignores an address that makes no sense', () => {
		expect(readView('year')).toBe('week');
		expect(readView('month')).toBe('month');
		expect(readDate('2026-02-30', '2026-12-23')).toBe('2026-12-23');
		expect(readDate('9999-01-01', '2026-12-23')).toBe('2026-12-23');
		expect(readDate('2026-12-30', '2026-12-23')).toBe('2026-12-30');
		expect(readDate(null, '2026-12-23')).toBe('2026-12-23');
	});
});

describe('the crew’s work', () => {
	it('lands on the person’s own day', () => {
		const days = entriesByDay([entry('2026-12-23T23:30:00Z'), entry('2026-12-24T03:00:00Z')], zone);
		expect(days.get('2026-12-24')).toHaveLength(2);
		expect(days.get('2026-12-23')).toBeUndefined();
	});

	it('gives each crew member with work a row, in the crew’s order, paused work included', () => {
		const rows = crewWork(['chitchat', 'money', 'design'], [routine(), routine({ id: 'b', agent: 'design', status: 'paused' })], [entry('2026-12-24T01:00:00Z')], zone);
		expect(rows.map((row) => row.agent)).toEqual(['money', 'design']);
		expect(rows[0].days.get('2026-12-24')).toHaveLength(1);
		expect(rows[1].days.size).toBe(0);
	});

	it('keeps a row for one-time work that is over but still on the board', () => {
		expect(crewWork(['chitchat'], [], [entry('2026-12-22T01:00:00Z', { agent: 'chitchat', run: ran('done') })], zone).map((row) => row.agent)).toEqual(['chitchat']);
	});

	it('shows the time where the person is', () => {
		expect(timeOf('2026-12-24T01:05:00Z', zone)).toBe('08:05');
		expect(timeOf('2026-12-24T01:05:00Z', undefined)).toBe('01:05');
	});

	it('is planned until it runs', () => {
		expect(entryState(entry('2026-12-24T01:00:00Z'))).toBe('planned');
		expect(entryState(entry('2026-12-23T01:00:00Z', { run: ran('failed') }))).toBe('failed');
		expect(entryState(entry('2026-12-23T01:00:00Z', { run: { ...ran('done'), status: 'queued' } }))).toBe('running');
	});

	it('says what matters most about someone right now', () => {
		const waiting = routine({ id: 'b', last_run: ran('waiting') });
		const running = routine({ id: 'c', last_run: ran('running') });
		expect(crewStatus([routine(), running, waiting], now, zone, 'en')).toEqual({ state: 'waiting', text: 'Needs your OK' });
		expect(crewStatus([routine(), running], now, zone, 'en')).toEqual({ state: 'running', text: 'Working now' });
		expect(crewStatus([routine({ next_run_at: '2026-12-28T01:00:00Z' }), routine()], now, zone, 'en')).toEqual({ state: 'on', text: 'Next tomorrow 08:00' });
		expect(crewStatus([routine({ status: 'paused' })], now, zone, 'en')).toEqual({ state: 'paused', text: 'Paused' });
		expect(crewStatus([], now, zone, 'en')).toEqual({ state: 'paused', text: 'Nothing planned' });
	});
});
