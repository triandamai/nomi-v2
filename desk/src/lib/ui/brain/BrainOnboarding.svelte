<script lang="ts">
	import { browser } from '$app/environment';
	import { ArrowUpRight, Check, Copy, RotateCcw } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import FilterTabs from '$ds/projects/FilterTabs.svelte';
	import { ONBOARDING_STEPS, type OnboardingRole } from '$lib/domain/brain';
	import { toast } from '$lib/ui/client.svelte';

	const STORAGE_KEY = 'nomi-desk-brain-onboarding-v1';

	let role = $state<string>('all');
	let completed = $state<string[]>([]);

	const ROLE_OPTIONS = [
		{ value: 'all', label: 'All roles' },
		{ value: 'engineer', label: 'Engineer' },
		{ value: 'product', label: 'Product & design' },
		{ value: 'gtm', label: 'GTM & ops' },
	];

	$effect(() => {
		if (!browser) return;
		try {
			const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '[]');
			if (Array.isArray(saved)) completed = saved.filter((x): x is string => typeof x === 'string');
		} catch {}
	});

	function persist(next: string[]) {
		completed = next;
		if (browser) {
			try {
				localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
			} catch {}
		}
	}

	function toggle(id: string) {
		persist(completed.includes(id) ? completed.filter((x) => x !== id) : [...completed, id]);
	}

	const filtered = $derived(
		role === 'all'
			? ONBOARDING_STEPS
			: ONBOARDING_STEPS.filter((s) => s.roles.includes(role as Exclude<OnboardingRole, 'all'>)),
	);

	const doneInView = $derived(filtered.filter((s) => completed.includes(s.id)).length);

	async function copyCommand(command: string) {
		try {
			await navigator.clipboard.writeText(command);
			toast('Command copied');
		} catch {
			toast('Select the command and copy it');
		}
	}
</script>

<div class="flex flex-col gap-6">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<div class="max-w-full overflow-x-auto">
			<FilterTabs label="Onboarding track" options={ROLE_OPTIONS} bind:value={role} />
		</div>
		<div class="flex items-center gap-3">
			<span class="font-mono text-caption text-text-2">{doneInView} / {filtered.length} done</span>
			{#if completed.length}
				<Button variant="ghost" label="Reset" iconStart={RotateCcw} onclick={() => persist([])} />
			{/if}
		</div>
	</div>

	<div class="overflow-hidden rounded-md border border-border bg-surface">
		{#each filtered as step (step.id)}
			{@const isDone = completed.includes(step.id)}
			<div class={['flex items-start gap-3 border-t border-border p-4 first:border-t-0', isDone && 'opacity-70']}>
				<button
					type="button"
					role="checkbox"
					aria-checked={isDone}
					aria-label={`Mark "${step.title}" as ${isDone ? 'incomplete' : 'complete'}`}
					onclick={() => toggle(step.id)}
					class={[
						'mt-0.5 inline-flex size-5 shrink-0 items-center justify-center rounded-xs border transition-colors',
						isDone ? 'border-accent bg-accent text-accent-ink' : 'border-border-strong bg-bg text-transparent hover:border-text-2',
					]}
				>
					<Check size={13} strokeWidth={2} />
				</button>

				<div class="min-w-0 flex-1">
					<div class="flex flex-wrap items-center gap-2">
						<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-label text-text-3">{step.phase}</span>
						<span class={['text-ui font-medium', isDone ? 'line-through text-text-3' : 'text-text']}>{step.title}</span>
					</div>
					<p class="mt-1 text-caption leading-normal text-text-2">{step.detail}</p>
					{#if step.command}
						<div class="mt-2 flex flex-wrap items-center gap-2">
							<code class="min-w-0 flex-1 overflow-x-auto rounded-xs bg-surface-2 px-2 py-1 font-mono text-caption text-text">{step.command}</code>
							<Button variant="secondary" label="Copy" iconStart={Copy} onclick={() => copyCommand(step.command!)} />
						</div>
					{/if}
					{#if step.href}
						<a href={step.href} class="mt-2 inline-flex items-center gap-1 text-caption text-accent hover:underline">
							Open in Desk <ArrowUpRight size={13} strokeWidth={1.5} />
						</a>
					{/if}
				</div>
			</div>
		{/each}
	</div>
</div>
