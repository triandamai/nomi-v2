<script lang="ts">
	import Mascot from '../agents/Mascot.svelte';

	type Props = { title: string; intro: string };
	let { title, intro }: Props = $props();
</script>

<div class="flex items-center gap-4">
	<Mascot agent="nomi" size={32} />
	<div class="flex min-w-0 flex-col gap-1">
		<h1 class="m-0 text-display font-semibold text-balance text-text">{title}</h1>
		<p class="m-0 text-body text-pretty text-text-2">{intro}</p>
	</div>
</div>
