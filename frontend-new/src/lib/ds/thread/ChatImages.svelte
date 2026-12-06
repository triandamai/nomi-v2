<script lang="ts" module>
	export type ChatImage = {
		src: string;
		/** "Image 1 of 3". */
		alt: string;
		/** The image as a download (`…?download`). */
		downloadHref: string;
	};
</script>

<script lang="ts">
	import { Download, LoaderCircle, Maximize2 } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';

	// Design System / Sora Studio → Images Sora makes: Chat / Images (tdtM7, Making ROQjl) and
	// Mobile / Images (Sgo9v, Making wY4tq); Flow / Chat — Images Sora makes. The images Sora made in
	// a reply, then one mono line on how many ("3 images"; what they cost is never shown). On a desktop
	// each is a 356 × 200 tile, two to a row 8 apart, on surface-2 with the border drawn inside it, Open
	// and Download in its corner (shown on hover and focus). On a phone the first takes the width at
	// 200 high and the rest go in pairs 140 high, 6 apart; tapping one opens it large, where it
	// downloads. While Sora is making the next one, it sits where it will land with its real step and
	// time ("Making image 3 · 00:09"), never a bar.
	type Props = {
		images: ChatImage[];
		meta: string;
		phone?: boolean;
		/** Open image `index` large; `trigger` gets focus back when it closes. */
		onopen: (index: number, trigger: HTMLElement) => void;
		/** The next image while Sora is still making it: its step and how long it's taken. */
		making?: { label: string; elapsed: string };
	};
	let { images, meta, phone = false, onopen, making }: Props = $props();

	const pairs = <T,>(items: T[]) => items.reduce<T[][]>((rows, item, index) => (index % 2 ? rows[rows.length - 1].push(item) : rows.push([item]), rows), []);
	type Tile = { image: ChatImage | null; index: number };
	// The image still being made sits where the next one will land, as a tile of its own.
	const tiles = $derived<Tile[]>([...images.map((image, index) => ({ image, index })), ...(making ? [{ image: null, index: images.length }] : [])]);
	const desktopRows = $derived(pairs(tiles));
	const phoneRows = $derived([tiles.slice(0, 1), ...pairs(tiles.slice(1))].filter((row) => row.length));
	const makingText = $derived(making ? m.chat_images_making({ label: making.label, elapsed: making.elapsed }) : '');
	const open = (index: number) => (event: MouseEvent) => onopen(index, event.currentTarget as HTMLElement);
</script>

<figure class="flex flex-col gap-2.5">
	{#if phone}
		<div class="flex flex-col gap-1.5">
			{#each phoneRows as row, rowIndex (rowIndex)}
				<div class="flex gap-1.5">
					{#each row as { image, index } (index)}
						{#if !image}
							<div data-image-tile role="status" class={['flex min-w-0 flex-1 flex-col items-center justify-center gap-1.5 rounded-md bg-surface-2 outline -outline-offset-1 outline-border', rowIndex === 0 ? 'h-50' : 'h-35']}>
								<span class="inline-flex animate-spin text-text-2 motion-reduce:animate-none"><Icon icon={LoaderCircle} size={16} /></span>
								<span class="font-mono text-label text-text-2">{makingText}</span>
							</div>
						{:else}
						<button
							type="button"
							data-image-tile
							aria-label={m.chat_image_open({ index: String(index + 1) })}
							onclick={open(index)}
							class={['relative min-w-0 flex-1 overflow-hidden rounded-md bg-surface-2 outline -outline-offset-1 outline-border focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus', rowIndex === 0 ? 'h-50' : 'h-35']}
						>
							<img src={image.src} alt={image.alt} class="size-full object-cover" />
						</button>
						{/if}
					{/each}
				</div>
			{/each}
		</div>
	{:else}
		<div class="flex flex-col gap-2">
			{#each desktopRows as row, rowIndex (rowIndex)}
				<div class="flex gap-2">
					{#each row as { image, index } (index)}
						{#if !image}
							<div data-image-tile role="status" class="flex h-50 w-89 flex-col items-center justify-center gap-1.5 rounded-md bg-surface-2 outline -outline-offset-1 outline-border">
								<span class="inline-flex animate-spin text-text-2 motion-reduce:animate-none"><Icon icon={LoaderCircle} size={16} /></span>
								<span class="font-mono text-label text-text-2">{makingText}</span>
							</div>
						{:else}
						<div data-image-tile class="group relative h-50 w-89 overflow-hidden rounded-md bg-surface-2 outline -outline-offset-1 outline-border">
							<img src={image.src} alt={image.alt} class="size-full object-cover" />
							<div class="absolute top-2.5 right-3.5 flex gap-1.5 opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100 motion-reduce:transition-none">
								<button
									type="button"
									aria-label={m.chat_image_open({ index: String(index + 1) })}
									onclick={open(index)}
									class="flex size-8 items-center justify-center rounded-sm border border-border bg-bg text-text hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
								>
									<Icon icon={Maximize2} size={14} />
								</button>
								<a
									href={image.downloadHref}
									download
									aria-label={m.chat_image_download({ index: String(index + 1) })}
									class="flex size-8 items-center justify-center rounded-sm border border-border bg-bg text-text hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
								>
									<Icon icon={Download} size={14} />
								</a>
							</div>
						</div>
						{/if}
					{/each}
				</div>
			{/each}
		</div>
	{/if}
	<figcaption class="font-mono text-label text-text-3">{meta}</figcaption>
</figure>
