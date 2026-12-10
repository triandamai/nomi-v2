<script lang="ts">
	import { tick } from 'svelte';
	import { Brain, ChevronDown, ChevronRight, LoaderCircle } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';

	// Design System / Chat responses → Board / Live thinking (VdFcJ): Chat / Live Thinking / Closed
	// (eVd8U) and Open (iVPyn). A row 4 tall-padded, 6 apart: the spinner while the agent works (the
	// brain in text-3 once it's done), the label in ui text-2, "(count)" in mono text-3 and the
	// chevron. Open, the paragraphs sit 8 under it behind a left rule in border-strong ([2,0,2,14],
	// 10 apart, ui text-3 at 1.6). The pen draws the body as long as its text; a live stream is held
	// at 240 and at its newest line, unless the person scrolled up to read. The count is words,
	// counted in the browser (the backend doesn't send reasoning tokens).
	type Props = {
		/** The agent is still thinking: the spinner, and the stream follows its newest line. */
		live?: boolean;
		/** "Thinking", or "Thought for 20s" once it's done. */
		label: string;
		/** How many words it has thought so far. */
		count: number;
		text: string;
		open?: boolean;
	};
	let { live = false, label, count, text, open = $bindable(false) }: Props = $props();

	const id = $props.id();
	const paragraphs = $derived(text.split(/\n\s*\n/).filter((part) => part.trim()));
	let body = $state<HTMLElement>();
	let following = true;

	function onscroll() {
		if (!body) return;
		following = body.scrollTop + body.clientHeight >= body.scrollHeight - 4;
	}

	$effect(() => {
		void text;
		if (!open || !live || !body || !following) return;
		const element = body;
		tick().then(() => (element.scrollTop = element.scrollHeight));
	});

	$effect(() => {
		if (!open) following = true;
	});
</script>

<div class="flex w-full min-w-0 flex-col gap-2">
	<button
		type="button"
		aria-expanded={open}
		aria-controls={id}
		onclick={() => (open = !open)}
		class="inline-flex cursor-pointer items-center gap-1.5 self-start rounded-xs py-1 text-ui text-text-2 outline-offset-2 hover:text-text focus-visible:outline-2 focus-visible:outline-focus"
	>
		{#if live}
			<span data-part="spinner" class="inline-flex animate-spin text-text-2 motion-reduce:animate-none"><Icon icon={LoaderCircle} size={14} /></span>
		{:else}
			<span data-part="brain" class="inline-flex text-text-3"><Icon icon={Brain} size={14} /></span>
		{/if}
		<span>{label}</span>
		<span aria-hidden="true" class="font-mono text-label text-text-3">({count})</span>
		<span class="sr-only">{live ? m.thinking_words_so_far({ count: String(count) }) : m.thinking_words({ count: String(count) })}</span>
		<span class="inline-flex text-text-3"><Icon icon={open ? ChevronDown : ChevronRight} size={12} /></span>
	</button>
	{#if open}
		<div {id} bind:this={body} {onscroll} data-part="thinking-body" class={['flex flex-col gap-2.5 border-l border-border-strong py-0.5 pl-3.25', live && 'max-h-60 overflow-y-auto']}>
			{#each paragraphs as paragraph, index (index)}<p class="text-ui leading-relaxed text-text-3">{paragraph}</p>{/each}
		</div>
	{/if}
</div>
