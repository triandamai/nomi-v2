import { addDays, dayName, parse, parseSlotTime, weekStart } from './dates';
import { DAYS, type Settings } from './types';

const sortedSlots = (s: Settings) => [...s.slots].sort((a, b) => DAYS.indexOf(a.day) - DAYS.indexOf(b.day));

/** Who posts on @nomibuild on a day: each slot goes to the next person, counting from the anchor week. */
export function rotationOwner(s: Settings, date: string): number | null {
	const slots = sortedSlots(s);
	const si = slots.findIndex((x) => x.day === dayName(date));
	if (si < 0 || !s.rotation.length) return null;
	const weeks = Math.round((parse(weekStart(date)).getTime() - parse(weekStart(s.anchor)).getTime()) / (7 * 864e5));
	const n = s.rotation.length;
	return s.rotation[(((weeks * slots.length + si) % n) + n) % n];
}

/** Every slot from `from` (inclusive) to the end of the week `weeks - 1` weeks later. */
export function rotationDates(s: Settings, from: string, weeks: number) {
	const out: { date: string; time: string; ownerId: number | null }[] = [];
	const ws = weekStart(from);
	for (let w = 0; w < weeks; w++)
		for (const slot of sortedSlots(s)) {
			const date = addDays(ws, 7 * w + DAYS.indexOf(slot.day));
			if (date >= from) out.push({ date, time: parseSlotTime(slot.time), ownerId: rotationOwner(s, date) });
		}
	return out;
}
