<script lang="ts">
	import { ImagePlus } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import { m } from '$lib/paraglide/messages';
	import type { Editing, Picture, Shelf } from '../editing.svelte';

	let { editing }: { editing: Editing } = $props();

	let problem = $state<string | null>(null);
	let pictures = $state.raw<Picture[] | null>(null);
	let isChoosing = $state(false);
	let shelf = $state.raw<Shelf | null>(null);
	let wish = $state<'new' | 'change' | null>(null);
	let shows = $state('');

	const WORDS_MAX = 400;
	const isInTheApp = $derived(/^\/(?!\/)/.test(editing.picture ?? editing.chosen?.src ?? ''));

	$effect(() => {
		void editing.shelf().then((now) => (shelf = now));
	});

	const start = (kind: 'new' | 'change') => {
		problem = null;
		wish = wish === kind ? null : kind;
	};

	const writeHere = (form: HTMLFormElement) => form.querySelector('textarea')?.focus({ preventScroll: true });

	async function make(event: SubmitEvent) {
		event.preventDefault();
		const words = shows.trim();
		if (!words || !wish) return;
		problem = null;
		const making = editing.makePicture(words, wish === 'change');
		wish = null;
		const failed = await making;
		shelf = await editing.shelf();
		if (failed === null) shows = '';
		else problem = failed === 402 ? m.canvas_picture_used_up() : failed === 404 ? m.canvas_picture_elsewhere() : m.canvas_picture_not_made();
	}

	async function add(chosen: File | string) {
		problem = null;
		const failed = await editing.addPicture(chosen);
		if (failed === null) isChoosing = false;
		else problem = failed === 415 ? m.canvas_picture_type() : failed === 413 ? m.canvas_picture_big() : failed === 402 ? m.canvas_save_full() : m.canvas_picture_failed();
	}

	function upload(event: Event & { currentTarget: HTMLInputElement }) {
		const file = event.currentTarget.files?.[0];
		event.currentTarget.value = '';
		if (file) void add(file);
	}

	async function choose() {
		isChoosing = !isChoosing;
		if (isChoosing) pictures = await editing.pictures();
	}
</script>

<div class="pf">
	<span class="pf-label">{m.canvas_picture()}</span>
	{#if shelf?.available}
		{#if editing.making}
			<p class="pf-note" role="status">{m.canvas_picture_making()}</p>
		{:else if shelf.left === 0}
			<p class="pf-note">{m.canvas_picture_used_up()}</p>
		{:else}
			<Button width="full" size="sm" onclick={() => start('new')}>{m.canvas_picture_new()}</Button>
			{#if isInTheApp}
				<Button width="full" size="sm" onclick={() => start('change')}>{m.canvas_picture_change()}</Button>
			{/if}
			{#if wish}
				<form class="pf-wish" onsubmit={make} {@attach writeHere}>
					<Textarea
						label={wish === 'new' ? m.canvas_picture_new_label() : m.canvas_picture_change_label()}
						placeholder={wish === 'new' ? m.canvas_picture_new_example() : m.canvas_picture_change_example()}
						rows={3}
						maxlength={WORDS_MAX}
						bind:value={shows}
					/>
					<Button type="submit" variant="primary" width="full" size="sm" disabled={!shows.trim()}>{m.canvas_picture_make()}</Button>
					<p class="pf-note pf-left">{m.canvas_picture_left({ count: String(shelf.left) })}</p>
				</form>
			{/if}
		{/if}
	{/if}
	<label class="pf-upload" aria-busy={editing.adding}>
		<Icon icon={ImagePlus} size={15} />
		<span>{m.canvas_picture_upload()}</span>
		<input type="file" accept="image/png,image/jpeg,image/webp,image/gif,image/avif,image/svg+xml" disabled={editing.adding} onchange={upload} />
	</label>
	<Button width="full" size="sm" disabled={editing.adding} onclick={() => void choose()}>{m.canvas_picture_media()}</Button>
	{#if isChoosing && pictures}
		{#if pictures.length === 0}
			<p class="pf-note">{m.canvas_picture_none()}</p>
		{:else}
			<div class="pf-pictures">
				{#each pictures as picture (picture.id)}
					<button type="button" aria-label={picture.name} title={picture.name} disabled={editing.adding} onclick={() => void add(picture.id)}><img src={picture.url} alt="" loading="lazy" /></button>
				{/each}
			</div>
		{/if}
	{/if}
	{#if problem}<p class="pf-problem" role="alert">{problem}</p>{/if}
</div>

<style>
	.pf {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.pf-label {
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
	}

	.pf-upload {
		position: relative;
		display: flex;
		min-height: 36px;
		align-items: center;
		justify-content: center;
		gap: 8px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-sm);
		background: var(--nv-elevated);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		cursor: pointer;
	}

	.pf-upload[aria-busy='true'] {
		opacity: 0.6;
	}

	.pf-upload:focus-within {
		outline: 2px solid var(--nv-accent);
		outline-offset: 1px;
	}

	.pf-upload input {
		position: absolute;
		inset: 0;
		width: 100%;
		cursor: pointer;
		opacity: 0;
	}

	.pf-wish {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding-block: 4px 8px;
	}

	.pf-left {
		font-variant-numeric: tabular-nums;
	}

	.pf-pictures {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(64px, 1fr));
		gap: 8px;
	}

	.pf-pictures button {
		aspect-ratio: 1;
		padding: 0;
		overflow: hidden;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface-2);
		cursor: pointer;
	}

	.pf-pictures button:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 1px;
	}

	.pf-pictures img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.pf-note,
	.pf-problem {
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		line-height: 1.5;
	}

	.pf-problem {
		color: var(--nv-danger);
	}

	@media (pointer: coarse), (max-width: 768px) {
		.pf-upload,
		.pf :global(.nv-btn) {
			min-height: 44px;
		}
	}
</style>
