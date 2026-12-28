import type { SandboxPhase } from './sandbox';

export type PreviewNote = 'starter' | 'updating' | 'asleep' | null;

export type PreviewNow = { url: string | null; phase: SandboxPhase; starter: boolean; nextLoading: boolean };

const ASLEEP: SandboxPhase[] = ['waking', 'stopped'];

export function previewFrame({ url, phase, starter, nextLoading }: PreviewNow): { url: string | null; note: PreviewNote } {
	if (!url) return { url: null, note: ASLEEP.includes(phase) ? 'asleep' : null };
	return { url, note: starter ? 'starter' : nextLoading ? 'updating' : null };
}

export function pageAddress(base: string, path: string): string {
	if (!path.startsWith('/') || path.startsWith('//')) return base;
	const relative = !/^[a-z][a-z\d+.-]*:/i.test(base);
	const at = new URL(base, 'https://preview.invalid');
	const page = new URL(path, 'https://preview.invalid');
	at.pathname = at.pathname.replace(/\/$/, '') + page.pathname;
	for (const [name, value] of page.searchParams) if (!at.searchParams.has(name)) at.searchParams.set(name, value);
	at.hash = page.hash;
	return relative ? at.pathname + at.search + at.hash : at.href;
}

export function typedPath(typed: string): string {
	const text = typed.trim().replace(/^https?:\/\/[^/?#]*/i, '');
	return `/${text.replace(/^[/\\]+/, '')}`;
}
