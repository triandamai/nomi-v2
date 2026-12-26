export type Codec = 'readWebp' | 'resize' | 'writeJpeg';
export type Limits = { width: number; height: number; quality: number };
export type Answer = { status: number; location: string | null; body: AsyncIterable<Uint8Array>; close: () => void };
export const PICTURE_HEADERS = { accept: 'image/*', 'user-agent': 'Mozilla/5.0 (compatible; picture-download/1.0)' };
export type Migration = { name: string; text: string };

export type Platform = {
	codecFile: (codec: Codec) => Promise<WebAssembly.Module>;
	shrinkToWebp: (picture: Uint8Array, limits: Limits) => Promise<Uint8Array<ArrayBuffer>>;
	longestSide: number;
	migrations: () => Migration[];
	openAddress: (url: URL, isAllowed: (address: string) => boolean, signal: AbortSignal) => Promise<Answer>;
};
