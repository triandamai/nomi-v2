<script lang="ts">
	import {
		BookOpen,
		File,
		FileImage,
		FileSpreadsheet,
		FileText,
		Folder,
		GitBranch,
		Link2,
		Palette,
		Presentation,
	} from '@lucide/svelte';
	import type { FileKind } from '$lib/domain/types';

	let { kind, size = 'sm' }: { kind: FileKind; size?: 'sm' | 'md' } = $props();

	const META: Record<FileKind, { icon: any; cls: string; label: string }> = {
		gdoc: { icon: FileText, cls: 'bg-crew-tara-bg text-crew-tara-ink', label: 'DOC' },
		gsheet: { icon: FileSpreadsheet, cls: 'bg-accent-bg text-accent', label: 'SHEET' },
		gslide: { icon: Presentation, cls: 'bg-crew-kala-bg text-crew-kala-ink', label: 'SLIDE' },
		gfolder: { icon: Folder, cls: 'bg-surface-2 text-text-2', label: 'DRIVE' },
		pdf: { icon: FileText, cls: 'bg-danger-bg text-danger', label: 'PDF' },
		image: { icon: FileImage, cls: 'bg-crew-rena-bg text-crew-rena-ink', label: 'IMG' },
		figma: { icon: Palette, cls: 'bg-crew-iris-bg text-crew-iris-ink', label: 'FIG' },
		github: { icon: GitBranch, cls: 'bg-surface-2 text-text', label: 'GIT' },
		wiki: { icon: BookOpen, cls: 'bg-accent-bg text-accent', label: 'WIKI' },
		file: { icon: File, cls: 'bg-surface-2 text-text-2', label: 'FILE' },
		link: { icon: Link2, cls: 'bg-surface-2 text-text-2', label: 'LINK' },
	};

	const m = $derived(META[kind] ?? META.link);
	const Icon = $derived(m.icon);
</script>

<span class={['inline-flex shrink-0 items-center justify-center rounded-sm', size === 'md' ? 'size-8' : 'size-6', m.cls]}>
	<Icon size={size === 'md' ? 16 : 13} strokeWidth={1.75} />
</span>
