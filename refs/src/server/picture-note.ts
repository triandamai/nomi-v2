import { findCategory, USES } from '../lib/categories.ts';
import { READABLE, type PictureNote, type Readable } from '../lib/ref-labels.ts';

const MOST_USES = 2;
const LONGEST_PART = 700;

const PARTS = {
	layout: { label: 'Layout', about: 'every part, where it sits and its share of the width or height' },
	type: { label: 'Type', about: 'sizes and weights relative to each other, and the kind of typeface' },
	colour: { label: 'Colour', about: 'which colour does which job' },
	space: { label: 'Space', about: 'corners, lines, gaps and how full it is' },
	lesson: { label: 'Worth learning', about: 'the one idea worth learning, and why it helps the person who uses it' },
} as const;
type Part = keyof typeof PARTS;
const PART_NAMES = Object.keys(PARTS) as Part[];

export const NOTE_QUESTION = `You see one design from a reference library: a screen, a website, a poster, a card, a package or a brand. A programmer will build a different app and learn from it, maybe without ever seeing the picture. When it is a photo of a device, describe only what is on the screen. Leave out the device itself, its status bar and everything around it.

Answer with JSON only, with exactly these fields:
- "readable": "yes" when you can tell every part of the design, "partly" when some parts are hidden, tilted or tiny, "no" when there is nothing arranged in it, like a plain texture or a photo.
- "uses": what a person mainly does on this screen, as a list with one of these names. Add a second name only when the screen clearly does both, the main one first. For a poster, a card, a package or a brand it is ["present"]:
${USES.map(({ key, about }) => `  "${key}": ${about}`).join('\n')}
${PART_NAMES.map((part) => `- "${part}": ${PARTS[part].about}`).join('\n')}

Write each text in plain English, in at most 40 words. Write only what is visible, and count things before you name a number. Say it when the picture shows more than one screen. No brand names. When "readable" is "no", leave "uses" and the texts empty.`;

export type PictureAnswer = PictureNote | { problem: string };

const isText = (value: unknown): value is string => typeof value === 'string' && value.trim() !== '';
const isReadable = (value: unknown): value is Exclude<Readable, ''> => READABLE.some((known) => known !== '' && known === value);

function parsed(answer: string): Record<string, unknown> | null {
	const inside = answer.slice(answer.indexOf('{'), answer.lastIndexOf('}') + 1);
	try {
		const value: unknown = JSON.parse(inside);
		return typeof value === 'object' && value !== null && !Array.isArray(value) ? (value as Record<string, unknown>) : null;
	} catch {
		return null;
	}
}

const areUses = (uses: unknown): uses is string[] => Array.isArray(uses) && uses.length > 0 && uses.length <= MOST_USES && uses.every((use) => findCategory('uses', use));

export function readPictureNote(answer: string): PictureAnswer {
	const fields = parsed(answer);
	if (!fields) return { problem: 'Answer with one JSON object and nothing else.' };
	const { readable, uses } = fields;
	if (!isReadable(readable)) return { problem: '"readable" must be "yes", "partly" or "no".' };
	if (readable === 'no') return { readable, uses: [], note: '' };
	if (!areUses(uses)) return { problem: `"uses" must be a list of one or two of these names: ${USES.map(({ key }) => key).join(', ')}.` };
	const lines: string[] = [];
	for (const part of PART_NAMES) {
		const text = fields[part];
		if (!isText(text)) return { problem: `"${part}" is missing.` };
		if (text.length > LONGEST_PART) return { problem: `"${part}" is too long. Use at most 40 words.` };
		lines.push(`${PARTS[part].label}: ${text.replace(/\s+/g, ' ').trim()}`);
	}
	return { readable, uses: [...new Set(uses)], note: lines.join('\n') };
}
