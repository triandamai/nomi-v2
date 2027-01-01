import type { Agent } from './agent-keys';
import type { ShownPicture } from './contact-sheet';
import { pictureKey, pictureStore, type PictureSize } from './pictures';

type Part = { type: 'text'; text: string } | { type: 'image'; data: string; mimeType: ShownPicture['mimeType'] };
export type Caller = Pick<Agent, 'keyId' | 'canAdd'> & { origin: string };
export type ToolAnswer = { content: Part[]; isError?: true };

export const text = (words: string): Part => ({ type: 'text', text: words });
export const image = ({ bytes, mimeType }: ShownPicture): Part => ({ type: 'image', data: Buffer.from(bytes).toString('base64'), mimeType });
export const refused = (words: string): ToolAnswer => ({ content: [text(words)], isError: true });

export async function pictureOf(id: string, size: PictureSize): Promise<Uint8Array | null> {
	try {
		const stream = await pictureStore(process.env).read(pictureKey(id, size));
		return stream && new Uint8Array(await new Response(stream).arrayBuffer());
	} catch (problem) {
		console.error(`The ${size} picture of ${id} could not be read.`, problem);
		return null;
	}
}
