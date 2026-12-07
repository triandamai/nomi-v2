<script lang="ts">
	import {
		Compass,
		Cpu,
		FolderKanban,
		Globe,
		Layers,
		Megaphone,
		Palette,
		Rocket,
		Shield,
		Smartphone,
		Sparkles,
		Terminal,
	} from '@lucide/svelte';
	import { PROJECT_COLOR_STYLES } from '$lib/domain/projects';
	import type { ProjectColor } from '$lib/domain/types';

	let {
		icon = 'folder-kanban',
		color = 'mint',
		size = 'sm',
	}: { icon?: string; color?: ProjectColor; size?: 'xs' | 'sm' | 'md' } = $props();

	const ICONS: Record<string, any> = {
		'folder-kanban': FolderKanban,
		rocket: Rocket,
		globe: Globe,
		smartphone: Smartphone,
		layers: Layers,
		sparkles: Sparkles,
		megaphone: Megaphone,
		shield: Shield,
		cpu: Cpu,
		palette: Palette,
		compass: Compass,
		terminal: Terminal,
	};

	const Icon = $derived(ICONS[icon] ?? FolderKanban);
	const tone = $derived(PROJECT_COLOR_STYLES[color] ?? PROJECT_COLOR_STYLES.mint);
	const box = $derived(size === 'md' ? 'size-7 rounded-sm' : size === 'xs' ? 'size-4.5 rounded-[4px]' : 'size-5 rounded-[5px]');
	const px = $derived(size === 'md' ? 16 : size === 'xs' ? 11 : 12);
</script>

<span class={['inline-flex shrink-0 items-center justify-center', box, tone.bg, tone.text]}>
	<Icon size={px} strokeWidth={1.75} />
</span>
