<script lang="ts">
	import { enhance } from '$app/forms';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import SiteShell from '$refs/components/SiteShell.svelte';
	import { GROUPS, type GroupKey } from '$refs/categories';

	let { data, form } = $props();

	const LISTS = [
		{ group: 'uses', hint: 'Pick one or two: what a person does on this screen.' },
		{ group: 'styles', hint: 'Pick every one that is clearly true.' },
		{ group: 'topics', hint: 'Pick only what it is really about.' },
		{ group: 'moves', hint: 'Leave empty when none fits.' },
	] as const;

	const ref = $derived(data.ref);
	const start = $derived(form?.edit ?? ref);
	let saving = $state(false);
	let scroller = $state<HTMLDivElement>();

	const READABLE_CHOICES = [
		{ value: '', label: 'Not checked' },
		{ value: 'yes', label: 'Yes' },
		{ value: 'partly', label: 'Partly' },
		{ value: 'no', label: 'No screen in it' },
	];

	const choices = (group: GroupKey) => GROUPS[group].options.map(({ key, label }) => ({ value: key, label }));
</script>

<svelte:head><title>Edit {ref.title} · Sora references</title></svelte:head>

<SiteShell>
	{#snippet actions()}
		<Button variant="ghost" size="sm" href="/ref/{ref.id}">Cancel</Button>
		<Button variant="primary" size="sm" type="submit" form="edit" loading={saving}>Save</Button>
	{/snippet}

	<div class="page" bind:this={scroller} data-nv-scroll>
		<form
			id="edit"
			method="POST"
			use:enhance={() => {
				saving = true;
				return async ({ update, result }) => {
					await update({ reset: false });
					saving = false;
					if (result.type === 'failure') scroller?.scrollTo({ top: 0 });
				};
			}}
		>
			<h1 class="sr-only">Edit {ref.title}</h1>
			{#if form?.problem}
				<div role="alert"><StateBanner kind="error" title="Not saved" detail={form.problem} /></div>
			{/if}
			<div class="top">
				{#if ref.width && ref.state !== 'hidden'}
					<img src="/picture/{ref.id}/small" alt={ref.title} style:background-color={ref.palette[0]} />
				{/if}
				<div class="fields">
					<Input name="title" label="Title" value={start.title} maxlength={80} required />
					<Textarea name="take" label="Take" value={start.take} rows={2} maxlength={300} />
					<Textarea name="skip" label="Skip" value={start.skip} rows={2} maxlength={300} />
					<Textarea name="note" label="How it is built" value={start.note} rows={8} maxlength={3000} />
					<div class="selects">
						<Select name="kind" label={GROUPS.kind.label} options={choices('kind')} value={start.kind} />
						<Select name="folder" label={GROUPS.folder.label} options={[{ value: '', label: 'No style' }, ...choices('folder')]} value={start.folder} />
						<Select name="subject" label={GROUPS.subject.label} options={choices('subject')} value={start.subject} />
						<Select name="character" label={GROUPS.character.label} options={choices('character')} value={start.character} />
						<Select name="readable" label="Can the screen be read?" options={READABLE_CHOICES} value={start.readable} />
					</div>
				</div>
			</div>
			{#each LISTS as { group, hint } (group)}
				<fieldset>
					<legend>{GROUPS[group].label}</legend>
					<p>{hint}</p>
					<ul>
						{#each GROUPS[group].options as { key, label, about } (key)}
							<li title={about || undefined}><Checkbox name={group} value={key} {label} checked={start[group].includes(key)} /></li>
						{/each}
					</ul>
				</fieldset>
			{/each}
		</form>
	</div>
</SiteShell>

<style>
	.page {
		min-height: 0;
		flex: 1;
		overflow-y: auto;
		padding: 8px 24px 40px;
	}

	form {
		display: flex;
		max-width: 880px;
		flex-direction: column;
		gap: 32px;
		margin-inline: auto;
	}

	.top {
		display: grid;
		grid-template-columns: 260px minmax(0, 1fr);
		align-items: start;
		gap: 24px;
	}

	.top:not(:has(img)) {
		grid-template-columns: minmax(0, 1fr);
	}

	img {
		width: 100%;
		max-height: 420px;
		border-radius: var(--nv-r-md);
		object-fit: cover;
		object-position: top;
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
	}

	.fields {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.selects {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 12px;
	}

	fieldset {
		min-width: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}

	legend {
		padding: 0;
		font-size: var(--nv-text-lg);
		font-weight: var(--nv-weight-medium);
	}

	fieldset p {
		margin: 2px 0 12px;
		color: var(--nv-text-2);
		font-size: var(--nv-text-body);
	}

	ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
		gap: 4px 16px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	@media (max-width: 768px) {
		.page {
			padding: 8px 16px calc(32px + env(safe-area-inset-bottom));
		}

		.top,
		.selects {
			grid-template-columns: minmax(0, 1fr);
		}

		img {
			max-height: 260px;
		}
	}
</style>
