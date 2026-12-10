import { DAYS } from './types';

const pad = (n: number) => String(n).padStart(2, '0');
export const iso = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
export function parse(s: string): Date {
	const [y, m, d] = s.split('-').map(Number);
	return new Date(y, m - 1, d);
}
export const isDate = (s: unknown): s is string => typeof s === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(s);
export function addDays(s: string, n: number): string {
	const d = parse(s);
	d.setDate(d.getDate() + n);
	return iso(d);
}
/** Monday of the week the day falls in. */
export function weekStart(s: string): string {
	const d = parse(s);
	d.setDate(d.getDate() - ((d.getDay() + 6) % 7));
	return iso(d);
}
export const dayName = (s: string) => DAYS[(parse(s).getDay() + 6) % 7];
/** Today in Jakarta, where the team posts. */
export function today(now = new Date()): string {
	return new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Jakarta', year: 'numeric', month: '2-digit', day: '2-digit' }).format(now);
}
/** "17.00–20.00" → "17:00": when a slot opens. */
export function parseSlotTime(t: string): string {
	const m = /^(\d{1,2})[.:](\d{2})/.exec(t.trim());
	return m ? `${pad(Number(m[1]))}:${m[2]}` : '';
}
export function fmtDate(s: string | null | undefined, opts: Intl.DateTimeFormatOptions = { day: 'numeric', month: 'short' }): string {
	return isDate(s) ? parse(s).toLocaleDateString('en-GB', opts) : '';
}
const dateTime = new Intl.DateTimeFormat('id-ID', { day: 'numeric', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit', hourCycle: 'h23', timeZone: 'Asia/Jakarta' });
export function fmtDateTime(s: string | null | undefined): string {
	return s ? dateTime.format(new Date(s)).replace(', ', ' ') : '';
}
