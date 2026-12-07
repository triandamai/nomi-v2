<script lang="ts">
	import { Check, Copy, Info, Lightbulb, ShieldAlert, TriangleAlert } from '@lucide/svelte';
	import type { MdBlock, MdCalloutKind, MdInline } from '$lib/domain/markdown';
	import { toast } from '$lib/ui/client.svelte';

	let { blocks }: { blocks: MdBlock[] } = $props();
	let copiedCode = $state('');

	async function copyBlock(code: string) {
		try {
			await navigator.clipboard.writeText(code);
			copiedCode = code;
			toast('Code copied');
			setTimeout(() => {
				if (copiedCode === code) copiedCode = '';
			}, 1800);
		} catch {
			toast('Select the code and copy it');
		}
	}

	const CALLOUT_STYLES: Record<MdCalloutKind, { accent: string; iconClass: string; icon: typeof Info }> = {
		note: { accent: 'border-l-border-strong', iconClass: 'text-text-2', icon: Info },
		tip: { accent: 'border-l-accent', iconClass: 'text-accent', icon: Lightbulb },
		warning: { accent: 'border-l-warning', iconClass: 'text-warning', icon: TriangleAlert },
		important: { accent: 'border-l-accent', iconClass: 'text-accent', icon: ShieldAlert },
	};
</script>

{#snippet renderInlines(nodes: MdInline[])}
	{#each nodes as node, idx (idx)}
		{#if node.type === 'text'}
			{node.text}
		{:else if node.type === 'strong'}
			<strong class="font-medium text-text">{@render renderInlines(node.children)}</strong>
		{:else if node.type === 'em'}
			<em class="italic">{@render renderInlines(node.children)}</em>
		{:else if node.type === 'strike'}
			<del class="text-text-3 line-through">{@render renderInlines(node.children)}</del>
		{:else if node.type === 'code'}
			<code class="rounded-xs border border-border bg-surface px-1.25 py-0.5 font-mono text-caption text-text">{node.text}</code>
		{:else if node.type === 'link'}
			{@const external = /^https?:\/\//i.test(node.href)}
			<a
				href={node.href}
				target={external ? '_blank' : undefined}
				rel={external ? 'noreferrer' : undefined}
				class="text-text underline decoration-border-strong underline-offset-3 hover:decoration-accent"
			>
				{@render renderInlines(node.children)}
			</a>
		{/if}
	{/each}
{/snippet}

<div class="flex flex-col gap-4.5 text-body leading-relaxed text-text-2">
	{#each blocks as block, bIdx (bIdx)}
		{#if block.type === 'heading'}
			{#if block.level === 1}
				<h1 id={block.id} class="scroll-mt-8 text-display font-medium tracking-display text-text">
					{@render renderInlines(block.inlines)}
				</h1>
			{:else if block.level === 2}
				<h2 id={block.id} class="group mt-6 scroll-mt-8 border-b border-border pb-2 text-heading font-medium text-text">
					<a href="#{block.id}" class="inline-flex items-baseline gap-2 hover:text-text">
						<span>{@render renderInlines(block.inlines)}</span>
						<span aria-hidden="true" class="font-mono text-caption text-text-3 opacity-0 transition-opacity group-hover:opacity-100">#</span>
					</a>
				</h2>
			{:else if block.level === 3}
				<h3 id={block.id} class="group mt-3 scroll-mt-8 text-body font-medium text-text">
					<a href="#{block.id}" class="inline-flex items-baseline gap-1.5">
						<span>{@render renderInlines(block.inlines)}</span>
						<span aria-hidden="true" class="font-mono text-caption text-text-3 opacity-0 transition-opacity group-hover:opacity-100">#</span>
					</a>
				</h3>
			{:else}
				<h4 id={block.id} class="mt-2 scroll-mt-8 text-ui font-medium text-text">
					{@render renderInlines(block.inlines)}
				</h4>
			{/if}
		{:else if block.type === 'paragraph'}
			<p>{@render renderInlines(block.inlines)}</p>
		{:else if block.type === 'hr'}
			<hr class="my-3 border-border" />
		{:else if block.type === 'code'}
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				<div class="flex items-center justify-between border-b border-border px-3.5 py-1.5">
					<span class="font-mono text-label text-text-3">{block.lang || 'text'}</span>
					<button
						type="button"
						onclick={() => copyBlock(block.code)}
						class="inline-flex items-center gap-1 rounded-xs px-1.5 py-0.5 font-mono text-label text-text-3 hover:bg-surface-2 hover:text-text"
					>
						{#if copiedCode === block.code}
							<Check size={12} strokeWidth={1.75} /> Copied
						{:else}
							<Copy size={12} strokeWidth={1.5} /> Copy
						{/if}
					</button>
				</div>
				<pre class="overflow-x-auto p-4 font-mono text-caption leading-code text-text"><code>{block.code}</code></pre>
			</div>
		{:else if block.type === 'callout'}
			{@const style = CALLOUT_STYLES[block.kind]}
			{@const CalloutIcon = style.icon}
			<aside class={['flex items-start gap-3 rounded-md border border-border border-l-2 bg-surface px-4 py-3.5', style.accent]}>
				<span class={['mt-0.5 shrink-0', style.iconClass]}><CalloutIcon size={15} strokeWidth={1.5} /></span>
				<div class="flex min-w-0 flex-1 flex-col gap-1 text-ui leading-normal text-text-2">
					<div class="font-mono text-label tracking-label text-text-3 uppercase">{block.title}</div>
					{#each block.paragraphs as p, pIdx (pIdx)}
						<p>{@render renderInlines(p)}</p>
					{/each}
				</div>
			</aside>
		{:else if block.type === 'blockquote'}
			<blockquote class="flex flex-col gap-2 border-l-2 border-border-strong pl-4 text-ui leading-normal text-text-2">
				{#each block.paragraphs as p, pIdx (pIdx)}
					<p>{@render renderInlines(p)}</p>
				{/each}
			</blockquote>
		{:else if block.type === 'list'}
			{#if block.ordered}
				<ol class="flex list-decimal flex-col gap-2 pl-5 text-ui leading-relaxed">
					{#each block.items as item, iIdx (iIdx)}
						<li class="pl-1">{@render renderInlines(item.inlines)}</li>
					{/each}
				</ol>
			{:else}
				<ul class="flex flex-col gap-2 text-ui leading-relaxed">
					{#each block.items as item, iIdx (iIdx)}
						<li class="flex items-start gap-2.5">
							{#if item.checked !== null}
								<span
									aria-hidden="true"
									class={[
										'mt-1 inline-flex size-4 shrink-0 items-center justify-center rounded-xs border',
										item.checked ? 'border-accent bg-accent text-accent-ink' : 'border-border-strong bg-surface text-transparent',
									]}
								>
									<Check size={11} strokeWidth={2} />
								</span>
							{:else}
								<span aria-hidden="true" class="mt-2.5 size-1 shrink-0 rounded-full bg-text-3"></span>
							{/if}
							<span class={item.checked ? 'text-text-3 line-through' : ''}>{@render renderInlines(item.inlines)}</span>
						</li>
					{/each}
				</ul>
			{/if}
		{:else if block.type === 'table'}
			<div class="overflow-x-auto rounded-md border border-border">
				<table class="w-full min-w-120 text-ui">
					<thead>
						<tr class="border-b border-border bg-surface text-left font-mono text-label tracking-label text-text-3 uppercase">
							{#each block.headers as header, hIdx (hIdx)}
								<th class="px-3.5 py-2.5 font-normal">{@render renderInlines(header)}</th>
							{/each}
						</tr>
					</thead>
					<tbody class="divide-y divide-border">
						{#each block.rows as row, rIdx (rIdx)}
							<tr>
								{#each row as cell, cIdx (cIdx)}
									<td class="px-3.5 py-2.5 align-top text-caption leading-normal text-text-2">{@render renderInlines(cell)}</td>
								{/each}
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}
	{/each}
</div>
