const MOST_BYTES = 16 * 1024 * 1024;

export class PictureProblem extends Error {}
export class KnownPicture extends PictureProblem {}
export class HeavyPicture extends PictureProblem {}

export const notPublic = () => new PictureProblem('"picture_url" is not a public web address.');

export async function readAll(body: AsyncIterable<Uint8Array>): Promise<Uint8Array> {
	const chunks: Uint8Array[] = [];
	let size = 0;
	for await (const chunk of body) {
		size += chunk.length;
		if (size > MOST_BYTES) throw new HeavyPicture('A picture can be at most 16 MB.');
		chunks.push(chunk);
	}
	return Buffer.concat(chunks);
}
