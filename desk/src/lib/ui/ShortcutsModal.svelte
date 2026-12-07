<script lang="ts">
	import { X } from '@lucide/svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { ui } from './client.svelte';

	const GLOBAL = [
		['⌘K', 'Open Command Palette'],
		['⌘⇧M', 'Switch Work / Chat mode'],
		['[', 'Toggle collapsible sidebar'],
		['⌘⇧L', 'Switch Light / Dark theme'],
		['N', 'Create new issue'],
		['P', 'Create new project'],
		['?', 'Show keyboard shortcuts'],
		['Esc', 'Close active drawer or modal'],
	];

	const NAV = [
		['G H', 'Go to Home'],
		['G I', 'Go to Inbox'],
		['G T', 'Go to My Work'],
		['G P', 'Go to Projects'],
		['G L', 'Go to All Issues'],
		['G C', 'Go to Calendar'],
		['G W', 'Go to Team Wiki'],
		['G B', 'Go to Source Brain'],
		['G M', 'Go to Team'],
		['G S', 'Go to Settings'],
	];

	function modal(d: HTMLDialogElement) {
		d.showModal();
	}
</script>

{#if ui.shortcuts}
	<dialog
		use:modal
		aria-label="Keyboard shortcuts"
		onclose={() => (ui.shortcuts = false)}
		onclick={(e) => e.target === e.currentTarget && (ui.shortcuts = false)}
		class="m-auto w-[min(540px,calc(100vw-2rem))] rounded-md border border-border-strong bg-surface p-0 text-text shadow-float backdrop:bg-overlay/50"
	>
		<div class="flex items-center justify-between border-b border-border px-4 py-3">
			<h2 class="text-ui font-semibold">Keyboard shortcuts</h2>
			<IconButton icon={X} label="Close" variant="ghost" onclick={() => (ui.shortcuts = false)} />
		</div>
		<div class="grid gap-6 p-5 sm:grid-cols-2">
			<div>
				<p class="mb-2.5 font-mono text-label tracking-label text-text-3 uppercase">Global</p>
				<ul class="flex flex-col gap-2">
					{#each GLOBAL as [k, l] (k)}
						<li class="flex items-center justify-between gap-3 text-caption">
							<span class="text-text-2">{l}</span>
							<kbd class="shrink-0 rounded-xs border border-border bg-bg px-1.5 py-0.5 font-mono text-label text-text">{k}</kbd>
						</li>
					{/each}
				</ul>
			</div>
			<div>
				<p class="mb-2.5 font-mono text-label tracking-label text-text-3 uppercase">Navigation chords</p>
				<ul class="flex flex-col gap-2">
					{#each NAV as [k, l] (k)}
						<li class="flex items-center justify-between gap-3 text-caption">
							<span class="text-text-2">{l}</span>
							<kbd class="shrink-0 rounded-xs border border-border bg-bg px-1.5 py-0.5 font-mono text-label text-text">{k}</kbd>
						</li>
					{/each}
				</ul>
			</div>
		</div>
	</dialog>
{/if}
