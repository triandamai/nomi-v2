import { LoaderCircle } from '@lucide/svelte';
import { m } from '$lib/paraglide/messages';
import { toasts } from '$lib/ds/overlays/toasts.svelte';

export type ExportFormat = 'pdf' | 'pptx' | 'mp4' | 'png';

export type ExportOptions = { target?: string | null; theme?: string | null };

export type Exported = { ok: true; blob: Blob; name: string; size: number } | { ok: false; reason: string | null };

const FILENAME = /filename="([^"]+)"/;

export async function exportVersion(sessionId: string, version: number, format: ExportFormat, fetcher: typeof fetch = fetch, options?: ExportOptions): Promise<Exported> {
	const params = new URLSearchParams({ format });
	const target = options?.target?.trim();
	const theme = options?.theme?.trim();
	if (target) params.set('target', target);
	if (theme) params.set('theme', theme);
	const response = await fetcher(`/chat/${encodeURIComponent(sessionId)}/api/design/versions/${version}/export?${params.toString()}`).catch(() => null);
	if (!response) return { ok: false, reason: null };
	if (!response.ok) {
		const body = await response.json().catch(() => null);
		return { ok: false, reason: typeof body?.error === 'string' ? body.error : null };
	}
	const blob = await response.blob();
	const name = FILENAME.exec(response.headers.get('content-disposition') ?? '')?.[1] ?? `version-${version}.${format}`;
	return { ok: true, blob, name, size: blob.size };
}

export function fileSize(bytes: number): string {
	if (bytes < 1024) return `${bytes}\u00a0B`;
	if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)}\u00a0KB`;
	return `${(bytes / (1024 * 1024)).toFixed(1)}\u00a0MB`;
}

export function saveFile(blob: Blob, name: string) {
	const url = URL.createObjectURL(blob);
	const link = document.createElement('a');
	link.href = url;
	link.download = name;
	link.click();
	setTimeout(() => URL.revokeObjectURL(url), 1000);
}

const KIND = { pdf: m.studio_export_kind_pdf, pptx: m.studio_export_kind_pptx, mp4: m.studio_export_kind_mp4, png: m.studio_export_kind_png };

export async function exportWithToasts(sessionId: string, version: number, format: ExportFormat, fetcher: typeof fetch = fetch, options?: ExportOptions): Promise<void> {
	const kind = KIND[format]();
	const making = toasts.show({ kind: 'info', icon: LoaderCircle, title: m.studio_export_making({ kind }), detail: m.studio_export_making_detail({ version: String(version) }), duration: 30 * 60_000 });
	const made = await exportVersion(sessionId, version, format, fetcher, options);
	toasts.dismiss(making);
	if (made.ok) {
		toasts.show({ kind: 'success', title: m.studio_export_ready({ kind }), detail: `${made.name} · ${fileSize(made.size)}`, action: { label: m.studio_export_download(), onclick: () => saveFile(made.blob, made.name) }, duration: 5 * 60_000 });
		return;
	}
	const charged = m.studio_export_nothing_charged();
	toasts.show({ kind: 'error', title: m.studio_export_failed({ kind }), detail: made.reason ? `${made.reason} · ${charged}` : charged, action: { label: m.studio_export_try_again(), onclick: () => void exportWithToasts(sessionId, version, format, fetcher, options) } });
}
