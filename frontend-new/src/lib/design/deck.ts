import type { StudioPreview } from './designStudio';

// A deck Sora made (html-ppt's runtime, `_runtime/html-ppt/`): its slides are `section.slide`, each
// with its speaker notes in `.notes`, `aside.notes` or `.speaker-notes`; `?preview=N` (from 1) shows
// one slide alone, as the runtime's presenter window does.

export type Slide = { title: string; notes: string };

const text = (html: string) =>
	html
		.replace(/<[^>]+>/g, ' ')
		.replace(/&nbsp;/g, ' ')
		.replace(/&amp;/g, '&')
		.replace(/&lt;/g, '<')
		.replace(/&gt;/g, '>')
		.replace(/&#39;|&apos;/g, "'")
		.replace(/&quot;/g, '"')
		.replace(/\s+/g, ' ')
		.trim();

const NOTES = /<(aside|div|p|section)\b[^>]*class="[^"]*\b(notes|speaker-notes)\b[^"]*"[^>]*>([\s\S]*?)<\/\1>/i;

/** The deck's slides in order: each one's first heading and its speaker notes, as plain text. */
export function deckOutline(html: string): Slide[] {
	const slides: Slide[] = [];
	const opening = /<section\b[^>]*class="([^"]*)"[^>]*>/gi;
	const starts: { at: number; body: number }[] = [];
	for (const match of html.matchAll(opening)) {
		if (match[1].split(/\s+/).includes('slide')) starts.push({ at: match.index ?? 0, body: (match.index ?? 0) + match[0].length });
	}
	starts.forEach((start, i) => {
		const end = html.indexOf('</section>', start.body);
		const next = starts[i + 1]?.at ?? html.length;
		const body = html.slice(start.body, end === -1 ? next : Math.min(end, next));
		const notes = NOTES.exec(body);
		const withoutNotes = notes ? body.replace(notes[0], '') : body;
		const heading = /<h[1-3]\b[^>]*>([\s\S]*?)<\/h[1-3]>/i.exec(withoutNotes);
		slides.push({ title: heading ? text(heading[1]) : '', notes: notes ? text(notes[3]) : '' });
	});
	return slides;
}

/** The chat's newest deck version. */
export function latestDeck(previews: StudioPreview[]): StudioPreview | null {
	return previews.filter((preview) => preview.kind === 'deck').sort((a, b) => b.version - a.version)[0] ?? null;
}

/** One slide alone, through the runtime's preview mode, served sandboxed with the version's files. */
export const slideSrc = (token: string, index: number) => `/design-preview/${encodeURIComponent(token)}/index.html?preview=${index + 1}`;
