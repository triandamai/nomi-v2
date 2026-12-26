declare module '*.wasm?module' {
	const file: WebAssembly.Module;
	export default file;
}

declare module 'cloudflare:workers' {
	type Shrunk = { response: () => Response };
	type Picture = {
		transform: (limits: { width: number; height: number; fit: 'scale-down' }) => Picture;
		output: (options: { format: 'image/webp'; quality: number; anim: boolean }) => Promise<Shrunk>;
	};
	export const env: { IMAGES: { input: (picture: ReadableStream<Uint8Array>) => Picture } };
}
