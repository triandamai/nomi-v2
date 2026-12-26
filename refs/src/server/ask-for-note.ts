import { NOTE_QUESTION, readPictureNote } from './picture-note.ts';
import type { PictureNote } from '../lib/ref-labels.ts';

const MOST_TRIES = 3;

type Part = { type: 'text'; text: string } | { type: 'image_url'; image_url: { url: string } };
export type Message = { role: 'user' | 'assistant'; content: string | Part[] };
export type Ask = (messages: Message[]) => Promise<string>;

export async function askForNote(ask: Ask, picture: Uint8Array): Promise<PictureNote> {
	const url = `data:image/webp;base64,${Buffer.from(picture).toString('base64')}`;
	const question: Message = { role: 'user', content: [{ type: 'text', text: NOTE_QUESTION }, { type: 'image_url', image_url: { url } }] };
	let correction: Message[] = [];
	let problem = '';
	for (let tries = 0; tries < MOST_TRIES; tries += 1) {
		const answer = await ask([question, ...correction]);
		const note = readPictureNote(answer);
		if (!('problem' in note)) return note;
		problem = note.problem;
		correction = [
			{ role: 'assistant', content: answer },
			{ role: 'user', content: `${problem} Send the whole answer again.` },
		];
	}
	throw new Error(problem);
}
