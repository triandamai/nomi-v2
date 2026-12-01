<script lang="ts">
	import { Download } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	// Legal / Document → Download PDF (W0Eua): the secondary button's look (border-strong, 30 high,
	// 12 at the sides) as a link that saves the file: the label, then the download glyph at 14 in
	// text-2. On a phone (tDKVF) it's the column's width, 40 high, the glyph first and the label at 500.
	// A link of its own: Button is the old app's twin and takes no `download`.
	type Props = { href: string; label: string; phone?: boolean };
	let { href, label, phone = false }: Props = $props();
</script>

<a
	{href}
	download
	class={[
		'inline-flex items-center justify-center gap-2 rounded-sm border border-border-strong text-ui text-text outline-offset-2 hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-focus',
		phone ? 'h-10 w-full font-medium' : 'h-7.5 px-2.75',
	]}
>
	{#if phone}<span class="inline-flex text-text"><Icon icon={Download} size={14} /></span>{/if}
	<span>{label}</span>
	{#if !phone}<span class="inline-flex text-text-2"><Icon icon={Download} size={14} /></span>{/if}
</a>
