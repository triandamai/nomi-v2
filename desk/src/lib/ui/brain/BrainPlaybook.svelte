<script lang="ts">
	import { Copy } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { ENGINEERING_RULES, LOCAL_DEV_COMMANDS } from '$lib/domain/brain';
	import Section from '$lib/ui/Section.svelte';
	import { toast } from '$lib/ui/client.svelte';

	async function copyCommand(command: string) {
		try {
			await navigator.clipboard.writeText(command);
			toast('Command copied');
		} catch {
			toast('Select the command and copy it');
		}
	}
</script>

<div class="flex flex-col gap-8">
	<Section title="Engineering & release governance" sub="Enforced by git hooks, CI, and Desk Releases">
		<div class="overflow-hidden rounded-md border border-border bg-surface">
			{#each ENGINEERING_RULES as rule (rule.title)}
				<div class="border-t border-border p-4 first:border-t-0">
					<h3 class="text-ui font-medium text-text">{rule.title}</h3>
					<p class="mt-1 text-caption leading-normal text-text-2">{rule.detail}</p>
				</div>
			{/each}
		</div>
	</Section>

	<Section title="Verified local commands" sub="Zero-to-running setup and PR workflow">
		<div class="flex flex-col gap-2.5">
			{#each LOCAL_DEV_COMMANDS as step (step.title)}
				<div class="rounded-md border border-border bg-surface p-3.5">
					<div class="flex flex-wrap items-center justify-between gap-2">
						<span class="text-ui font-medium text-text">{step.title}</span>
						<Button variant="secondary" label="Copy" iconStart={Copy} onclick={() => copyCommand(step.command)} />
					</div>
					<pre class="mt-2 overflow-x-auto rounded-xs bg-surface-2 px-2.5 py-2 font-mono text-caption text-text"><code>{step.command}</code></pre>
					<p class="mt-1.5 text-caption text-text-3">{step.detail}</p>
				</div>
			{/each}
		</div>
	</Section>
</div>
