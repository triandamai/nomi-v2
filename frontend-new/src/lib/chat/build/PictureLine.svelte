<script lang="ts">
	import type { AppPicture } from '$lib/adapters/blocks';
	import { m } from '$lib/paraglide/messages';
	import MediaBlock from '$lib/ui/blocks/MediaBlock.svelte';
	import LineNote from './LineNote.svelte';

	let { pictures }: { pictures: AppPicture[] } = $props();

	const made = $derived(pictures.filter((picture) => picture.state === 'made').length);
	const isSettled = $derived(pictures.every((picture) => picture.state !== 'waiting'));
	const text = $derived.by(() => {
		const count = String(pictures.length);
		if (made === 0 && !isSettled) return pictures.length === 1 ? m.pictures_making_one() : m.pictures_making({ count });
		if (made < pictures.length) return m.pictures_some({ done: String(made), count });
		return pictures.length === 1 ? m.pictures_done_one() : m.pictures_done({ count });
	});
</script>

<div class="pl-root">
	<LineNote {text} detail={isSettled && made < pictures.length ? m.pictures_not_all() : undefined} />
	<MediaBlock kind="image" compact images={pictures.map(({ url, alt, state }) => ({ url, alt, state }))} />
</div>

<style>
	.pl-root {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 8px;
	}
</style>
