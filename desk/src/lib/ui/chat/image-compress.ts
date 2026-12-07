export type CompressedImageResult = {
	file: File;
	previewUrl: string;
	width: number;
	height: number;
	originalBytes: number;
	compressedBytes: number;
	savedPct: number;
	hd: boolean;
};

const MAX_BYTES = 2 * 1024 * 1024;

function replaceExt(name: string, ext: string): string {
	const base = name.replace(/\.[^.]+$/, '') || 'image';
	return `${base}.${ext}`;
}

export async function compressChatImage(input: File, opts: { hd?: boolean } = {}): Promise<CompressedImageResult> {
	const hd = Boolean(opts.hd);
	const originalBytes = input.size;

	// Preserve animated GIFs directly if within the 2 MB server limit
	if (input.type === 'image/gif' && input.size <= MAX_BYTES) {
		const url = URL.createObjectURL(input);
		const dims = await readDimensions(url);
		return {
			file: input,
			previewUrl: url,
			width: dims.width,
			height: dims.height,
			originalBytes,
			compressedBytes: input.size,
			savedPct: 0,
			hd,
		};
	}

	const maxDim = hd ? 2400 : 1600;
	let quality = hd ? 0.88 : 0.8;

	const bitmap = await createImageBitmap(input);
	try {
		const scale = Math.min(1, maxDim / Math.max(bitmap.width, bitmap.height, 1));
		const width = Math.max(1, Math.round(bitmap.width * scale));
		const height = Math.max(1, Math.round(bitmap.height * scale));

		const canvas = document.createElement('canvas');
		canvas.width = width;
		canvas.height = height;
		const ctx = canvas.getContext('2d');
		if (!ctx) throw new Error('Canvas 2D context unavailable');
		ctx.imageSmoothingEnabled = true;
		ctx.imageSmoothingQuality = 'high';
		ctx.drawImage(bitmap, 0, 0, width, height);

		let blob = await encodeCanvas(canvas, 'image/webp', quality);
		// Retry at lower quality if still over 1.8 MB
		while (blob && blob.size > 1.8 * 1024 * 1024 && quality > 0.45) {
			quality = Number((quality - 0.12).toFixed(2));
			blob = await encodeCanvas(canvas, 'image/webp', quality);
		}
		if (!blob || blob.type !== 'image/webp') {
			blob = await encodeCanvas(canvas, 'image/jpeg', quality);
		}
		if (!blob) throw new Error('Image compression failed.');

		const ext = blob.type === 'image/webp' ? 'webp' : 'jpg';
		const outFile = new File([blob], replaceExt(input.name || 'screenshot.png', ext), {
			type: blob.type,
			lastModified: Date.now(),
		});
		const previewUrl = URL.createObjectURL(outFile);
		const savedPct = originalBytes > 0 ? Math.max(0, Math.round((1 - outFile.size / originalBytes) * 100)) : 0;

		return {
			file: outFile,
			previewUrl,
			width,
			height,
			originalBytes,
			compressedBytes: outFile.size,
			savedPct,
			hd,
		};
	} finally {
		bitmap.close();
	}
}

function encodeCanvas(canvas: HTMLCanvasElement, mime: string, quality: number): Promise<Blob | null> {
	return new Promise((resolve) => canvas.toBlob((b) => resolve(b), mime, quality));
}

function readDimensions(url: string): Promise<{ width: number; height: number }> {
	return new Promise((resolve) => {
		const img = new Image();
		img.onload = () => resolve({ width: img.naturalWidth || 0, height: img.naturalHeight || 0 });
		img.onerror = () => resolve({ width: 0, height: 0 });
		img.src = url;
	});
}

export function formatBytes(bytes: number | null | undefined): string {
	if (!bytes || bytes <= 0) return '0 B';
	if (bytes < 1024) return `${bytes} B`;
	if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
	return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}
