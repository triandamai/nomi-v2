<script lang="ts">
	import { Code2, Cpu, Layers, Megaphone, Palette, Sparkles, Target, Users } from '@lucide/svelte';

	let { icon = 'users', boxed = false, size = 15 }: { icon?: string; boxed?: boolean; size?: number } = $props();

	const ICONS: Record<string, any> = {
		palette: Palette,
		code: Code2,
		megaphone: Megaphone,
		target: Target,
		cpu: Cpu,
		sparkles: Sparkles,
		layers: Layers,
		users: Users,
	};

	const BOX_TONE: Record<string, string> = {
		palette: 'bg-crew-iris-bg text-crew-iris-ink',
		code: 'bg-crew-tara-bg text-crew-tara-ink',
		megaphone: 'bg-crew-kala-bg text-crew-kala-ink',
		target: 'bg-accent-bg text-accent',
		cpu: 'bg-crew-rena-bg text-crew-rena-ink',
		sparkles: 'bg-crew-sora-bg text-crew-sora-ink',
		layers: 'bg-crew-dana-bg text-crew-dana-ink',
		users: 'bg-surface-2 text-text-2',
	};

	const Icon = $derived(ICONS[icon] ?? Users);
	const tone = $derived(BOX_TONE[icon] ?? BOX_TONE.users);
</script>

{#if boxed}
	<span class={['inline-flex size-9 shrink-0 items-center justify-center rounded-sm', tone]}>
		<Icon size={size} strokeWidth={1.75} />
	</span>
{:else}
	<Icon size={size} strokeWidth={1.75} class="shrink-0" />
{/if}
