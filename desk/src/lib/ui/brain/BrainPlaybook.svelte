<script lang="ts">
	import { Check, Copy } from '@lucide/svelte';
	import { ENGINEERING_RULES, LOCAL_DEV_COMMANDS } from '$lib/domain/brain';
	import { toast } from '$lib/ui/client.svelte';

	let copied = $state('');

	async function copyCommand(command: string) {
		try {
			await navigator.clipboard.writeText(command);
			copied = command;
			toast('Command copied');
			setTimeout(() => {
				if (copied === command) copied = '';
			}, 1800);
		} catch {
			toast('Select the command and copy it');
		}
	}
</script>

<div class="flex flex-col gap-12">
	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Engineering & release governance</h2>
			<p class="text-ui text-text-3">Enforced by git hooks, CI workflows, and Desk Releases.</p>
		</div>
		<ol class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
			{#each ENGINEERING_RULES as rule, idx (rule.title)}
				<li class="flex items-start gap-4 px-4 py-3.5">
					<span class="mt-0.5 font-mono text-label text-text-3 tabular-nums">0{idx + 1}</span>
					<div class="min-w-0 flex-1">
						<h3 class="text-ui font-medium text-text">{rule.title}</h3>
						<p class="mt-0.5 text-caption leading-relaxed text-text-2">{rule.detail}</p>
					</div>
				</li>
			{/each}
		</ol>
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Verified local commands</h2>
			<p class="text-ui text-text-3">Zero-to-running setup and pull request workflow.</p>
		</div>
		<div class="flex flex-col gap-3">
			{#each LOCAL_DEV_COMMANDS as step (step.title)}
				<div class="overflow-hidden rounded-md border border-border bg-surface">
					<div class="flex items-center justify-between gap-2 border-b border-border px-3.5 py-2">
						<span class="text-caption font-medium text-text">{step.title}</span>
						<button
							type="button"
							onclick={() => copyCommand(step.command)}
							class="inline-flex items-center gap-1 rounded-xs px-1.5 py-0.5 font-mono text-label text-text-3 hover:bg-surface-2 hover:text-text"
						>
							{#if copied === step.command}
								<Check size={12} strokeWidth={1.75} /> Copied
							{:else}
								<Copy size={12} strokeWidth={1.5} /> Copy
							{/if}
						</button>
					</div>
					<pre class="overflow-x-auto bg-bg px-3.5 py-2.5 font-mono text-caption text-text"><code>{step.command}</code></pre>
					<p class="border-t border-border px-3.5 py-2 text-caption text-text-3">{step.detail}</p>
				</div>
			{/each}
		</div>
	</section>
</div>
