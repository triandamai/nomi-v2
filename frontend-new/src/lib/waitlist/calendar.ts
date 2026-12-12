export type LaunchEvent = { date: string; title: string; details: string; url: string };

const compact = (iso: string) => iso.replaceAll('-', '');

function nextDay(iso: string) {
	const day = new Date(`${iso}T00:00:00Z`);
	day.setUTCDate(day.getUTCDate() + 1);
	return day.toISOString().slice(0, 10);
}

const escapeText = (text: string) => text.replace(/\\/g, '\\\\').replace(/;/g, '\\;').replace(/,/g, '\\,').replace(/\r?\n/g, '\\n');

const encoder = new TextEncoder();

function fold(line: string) {
	const parts: string[] = [];
	let current = '';
	let size = 0;
	for (const char of line) {
		const bytes = encoder.encode(char).length;
		if (size + bytes > (parts.length === 0 ? 75 : 74)) {
			parts.push(current);
			current = '';
			size = 0;
		}
		current += char;
		size += bytes;
	}
	parts.push(current);
	return parts.join('\r\n ');
}

export function launchCalendar(event: LaunchEvent, stamp: Date) {
	const lines = [
		'BEGIN:VCALENDAR',
		'VERSION:2.0',
		'PRODID:-//Nomi//Waitlist//ID',
		'CALSCALE:GREGORIAN',
		'METHOD:PUBLISH',
		'BEGIN:VEVENT',
		`UID:launch-${compact(event.date)}@nomi.build`,
		`DTSTAMP:${stamp.toISOString().replace(/\.\d{3}/, '').replace(/[-:]/g, '')}`,
		`DTSTART;VALUE=DATE:${compact(event.date)}`,
		`DTEND;VALUE=DATE:${compact(nextDay(event.date))}`,
		`SUMMARY:${escapeText(event.title)}`,
		`DESCRIPTION:${escapeText(`${event.details}\n${event.url}`)}`,
		`URL:${event.url}`,
		'END:VEVENT',
		'END:VCALENDAR',
	];
	return `${lines.map(fold).join('\r\n')}\r\n`;
}

export function googleCalendarUrl(event: LaunchEvent) {
	const params = new URLSearchParams({
		action: 'TEMPLATE',
		text: event.title,
		dates: `${compact(event.date)}/${compact(nextDay(event.date))}`,
		details: `${event.details}\n${event.url}`,
	});
	return `https://calendar.google.com/calendar/render?${params}`;
}
