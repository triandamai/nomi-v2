<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils.ts';

	type Props = HTMLAttributes<HTMLDivElement> & {
		src: string;
		alt: string;
		shape?: string;
		eager?: boolean;
	};

	const RETRY_MS = 3000;
	const RETRIES = import.meta.env.DEV ? 60 : 0;

	let { src, alt, shape = '4/3', eager = false, class: className, ...rest }: Props = $props();

	let img: HTMLImageElement | undefined = $state();
	let missing = $state(false);
	let tries = $state(0);

	const address = $derived(tries === 0 ? src : `${src}${src.includes('?') ? '&' : '?'}try=${tries}`);

	$effect(() => {
		if (img?.complete && img.naturalWidth === 0) missing = true;
	});

	$effect(() => {
		if (!missing || tries >= RETRIES) return;
		const again = setTimeout(() => (tries += 1), RETRY_MS);
		return () => clearTimeout(again);
	});
</script>

<div
	data-slot="picture"
	role={missing ? 'img' : undefined}
	aria-label={missing ? alt : undefined}
	class={cn('relative w-full overflow-hidden bg-muted', className)}
	style:aspect-ratio={shape}
	{...rest}
>
	<img
		bind:this={img}
		src={address}
		{alt}
		loading={eager ? 'eager' : 'lazy'}
		decoding="async"
		class={cn('absolute inset-0 size-full object-cover', missing && 'invisible')}
		onload={() => (missing = false)}
		onerror={() => (missing = true)}
	/>
</div>
