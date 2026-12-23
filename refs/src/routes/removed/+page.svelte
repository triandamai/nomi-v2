<script lang="ts">
	import { enhance } from '$app/forms';
	import { Check } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Quiet from '$refs/components/Quiet.svelte';
	import SiteShell from '$refs/components/SiteShell.svelte';

	let { data } = $props();

	let chosen = $state<string[]>([]);
	let restoring = $state(false);

	const isEverythingChosen = $derived(chosen.length === data.refs.length);
	const chooseAll = () => (chosen = isEverythingChosen ? [] : data.refs.map(({ id }) => id));
</script>

<svelte:head><title>Removed · Sora references</title></svelte:head>

{#snippet chooseAllButton()}
	<Button size="sm" onclick={chooseAll}>{isEverythingChosen ? 'Choose none' : 'Choose all'}</Button>
{/snippet}

<SiteShell actions={data.refs.length ? chooseAllButton : undefined}>
	{#if data.refs.length}
		<form
			method="POST"
			action="?/restore"
			use:enhance={() => {
				restoring = true;
				return async ({ result, update }) => {
					await update();
					if (result.type === 'success') chosen = [];
					restoring = false;
				};
			}}
		>
			<div class="page" class:choosing={chosen.length > 0} data-nv-scroll>
				<h1 class="sr-only">Removed</h1>
				<ul aria-label="Choose designs to bring back">
					{#each data.refs as ref (ref.id)}
						<li>
							<label>
								<input type="checkbox" name="id" value={ref.id} bind:group={chosen} aria-label={ref.title} />
								{#if ref.hasPicture}
									<img src="/removed/{ref.id}" alt="" loading="lazy" decoding="async" />
								{:else}
									<span class="note">{ref.title}</span>
								{/if}
								<span class="mark" aria-hidden="true"><Icon icon={Check} size={14} /></span>
							</label>
						</li>
					{/each}
				</ul>
			</div>
			{#if chosen.length}
				<div class="place">
					<div class="bar">
						<p role="status">{chosen.length} chosen</p>
						<Button type="submit" variant="primary" loading={restoring}>Bring back</Button>
					</div>
				</div>
			{/if}
		</form>
	{:else}
		<Quiet line="Nothing is removed." heading><Button href="/" size="sm">See all designs</Button></Quiet>
	{/if}
</SiteShell>

<style>
	form {
		position: relative;
		display: flex;
		min-height: 0;
		flex: 1;
	}

	.page {
		flex: 1;
		overflow-y: auto;
		padding: 8px 24px 40px;
	}

	.choosing {
		padding-bottom: 112px;
	}

	p {
		margin: 0;
	}

	ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
		gap: 4px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	label {
		position: relative;
		display: block;
		overflow: hidden;
		aspect-ratio: 1;
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-tap-highlight-color: transparent;
	}

	input {
		position: absolute;
		inset: 0;
		margin: 0;
		opacity: 0;
		cursor: inherit;
	}

	img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: top;
		transition: opacity var(--nv-dur-fast) ease;
	}

	.note {
		display: flex;
		height: 100%;
		align-items: flex-end;
		padding: 12px;
		font-size: var(--nv-text-meta);
	}

	.mark {
		position: absolute;
		right: 8px;
		bottom: 8px;
		display: inline-flex;
		width: 24px;
		height: 24px;
		align-items: center;
		justify-content: center;
		border: 2px solid #fff;
		border-radius: var(--nv-r-pill);
		background: rgb(0 0 0 / 0.25);
		box-shadow: 0 0 0 1px rgb(0 0 0 / 0.2);
		color: transparent;
	}

	:checked ~ .mark {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	:checked ~ img {
		opacity: 0.6;
	}

	label:has(:focus-visible) {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.place {
		position: absolute;
		inset: auto 16px calc(20px + env(safe-area-inset-bottom));
		display: flex;
		justify-content: center;
		pointer-events: none;
	}

	.bar {
		display: flex;
		width: min(440px, 100%);
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 10px 10px 10px 24px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-elevated);
		box-shadow:
			0 0 0 1px var(--nv-border),
			var(--nv-shadow-float);
		font-size: var(--nv-text-control);
		font-variant-numeric: tabular-nums;
		pointer-events: auto;
	}

	.bar > :global(.nv-btn) {
		border-radius: var(--nv-r-pill);
	}

	@media (max-width: 768px) {
		.page {
			padding-inline: 16px;
		}

		ul {
			grid-template-columns: repeat(3, minmax(0, 1fr));
			gap: 2px;
		}

		label {
			border-radius: 0;
		}
	}
</style>
