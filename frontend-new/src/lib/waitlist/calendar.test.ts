import { describe, expect, it } from 'vitest';
import { googleCalendarUrl, launchCalendar } from './calendar';

const launch = {
	date: '2027-02-07',
	title: 'Nomi rilis',
	details: 'Hari pertama Nomi. Kru siap bikinin aplikasi buat usahamu, dari kasir sampai stok gudang.',
	url: 'https://nomi.build/waitlist',
};

describe('the launch day in a calendar', () => {
	it('is one all-day event on the launch date that calendar apps can import', () => {
		const file = launchCalendar(launch, new Date('2026-12-12T03:04:05.678Z'));
		const lines = file.split('\r\n');
		expect(lines[0]).toBe('BEGIN:VCALENDAR');
		expect(lines).toContain('DTSTART;VALUE=DATE:20270207');
		expect(lines).toContain('DTEND;VALUE=DATE:20270208');
		expect(lines).toContain('DTSTAMP:20261212T030405Z');
		expect(lines).toContain('UID:launch-20270207@nomi.build');
		expect(lines).toContain('SUMMARY:Nomi rilis');
		expect(file.endsWith('END:VCALENDAR\r\n')).toBe(true);
	});

	it('escapes commas and line breaks and folds long lines at 75 bytes', () => {
		const file = launchCalendar(launch, new Date('2026-12-12T00:00:00Z'));
		const unfolded = file.replace(/\r\n /g, '');
		expect(unfolded).toContain('DESCRIPTION:Hari pertama Nomi. Kru siap bikinin aplikasi buat usahamu\\, dari kasir sampai stok gudang.\\nhttps://nomi.build/waitlist');
		for (const line of file.split('\r\n')) expect(new TextEncoder().encode(line).length).toBeLessThanOrEqual(75);
	});

	it('crosses a month end for the day after', () => {
		expect(launchCalendar({ ...launch, date: '2027-01-31' }, new Date())).toContain('DTEND;VALUE=DATE:20270201');
	});

	it('opens the same day in Google Calendar', () => {
		const url = new URL(googleCalendarUrl(launch));
		expect(url.origin + url.pathname).toBe('https://calendar.google.com/calendar/render');
		expect(url.searchParams.get('action')).toBe('TEMPLATE');
		expect(url.searchParams.get('dates')).toBe('20270207/20270208');
		expect(url.searchParams.get('text')).toBe('Nomi rilis');
		expect(url.searchParams.get('details')).toContain('https://nomi.build/waitlist');
	});
});
