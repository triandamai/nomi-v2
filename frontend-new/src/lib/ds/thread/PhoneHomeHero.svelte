<script lang="ts">
	import Mascot from '../agents/Mascot.svelte';

	type Props = { title: string; intro: string };
	let { title, intro }: Props = $props();
</script>

<div class="relative flex flex-col items-center overflow-hidden px-8 pt-16 pb-10 text-center">
	<div class="aura-fade bg-aura pointer-events-none absolute inset-0 opacity-65" data-home-grid aria-hidden="true"></div>
	<div class="relative"><Mascot agent="nomi" size={96} /></div>
	<h1 class="relative mt-6 text-phone-large font-semibold tracking-phone-large text-balance text-text">{title}</h1>
	<p class="relative mt-2 max-w-xs text-phone text-pretty text-text-2">{intro}</p>
</div>

<style>
	.aura-fade {
		mask-image: radial-gradient(ellipse 90% 80% at 50% 28%, black 18%, transparent 88%);
	}
</style>
