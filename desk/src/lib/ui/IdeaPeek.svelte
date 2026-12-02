<script lang="ts">
	import { page } from '$app/state';
	import Button from '$ds/actions/Button.svelte';
	import { addDays, fmtDate } from '$lib/domain/dates';
	import { PILLARS, PLATFORMS } from '$lib/domain/types';
	import Peek from './Peek.svelte';
	import Person from './Person.svelte';
	import { api, FieldErrors, openPost, ui } from './client.svelte';
	import { memberName, type Workspace } from './ws';

	const ws = $derived(page.data.ws as Workspace);
	let f = $state({ text: '', refs: '', pillar: '', platform: '', status: 'open' });
	let errors = $state<Record<string, string>>({});
	let confirmDelete = $state(false);

	$effect.pre(() => {
		const i = ui.idea;
		if (!i) return;
		f = { text: i.text, refs: i.refs.join('\n'), pillar: i.pillar, platform: i.platform, status: i.status };
		errors = {};
		confirmDelete = false;
	});
	const close = () => (ui.idea = null);
	async function save() {
		try {
			await api('PUT', `/api/ideas/${ui.idea!.id}`, { ...f, refs: f.refs.split('\n') }, 'Saved');
			close();
		} catch (e) {
			if (e instanceof FieldErrors) errors = e.errors;
		}
	}
	function schedule() {
		const i = ui.idea!;
		close();
		openPost(null, { title: i.text.split('\n')[0].slice(0, 90), caption: i.text, refs: i.refs, pillar: i.pillar, platform: i.platform || 'Instagram', ideaId: i.id, date: addDays(ws.today, 1), ownerId: page.data.user.memberId });
	}
	const sel = 'h-8 w-full rounded-xs border border-transparent bg-transparent px-2 text-ui outline-none hover:bg-surface-2 focus:border-accent focus:bg-surface';
</script>

<Peek open={!!ui.idea} title="Idea" onclose={close}>
	{#snippet meta()}
		{#if ui.idea}<Person name={memberName(ws, ui.idea.authorId)} /><span>· {fmtDate(ui.idea.createdAt.slice(0, 10))}</span>{/if}
	{/snippet}
	<div class="flex flex-col gap-4">
		<label for="i-text" class="sr-only">Idea</label>
		<textarea id="i-text" bind:value={f.text} rows="5" class="w-full resize-y bg-transparent text-body leading-relaxed outline-none"></textarea>
		{#if errors.text}<p class="text-caption text-danger">{errors.text}</p>{/if}
		<dl class="grid grid-cols-[112px_minmax(0,1fr)] items-center gap-x-2 gap-y-0.5 text-ui">
			<dt class="text-text-3"><label for="i-pillar">Pillar</label></dt>
			<dd><select id="i-pillar" bind:value={f.pillar} class={sel}><option value="">—</option>{#each PILLARS as p (p)}<option>{p}</option>{/each}</select></dd>
			<dt class="text-text-3"><label for="i-platform">Platform</label></dt>
			<dd><select id="i-platform" bind:value={f.platform} class={sel}><option value="">Any</option>{#each PLATFORMS as p (p)}<option>{p}</option>{/each}</select></dd>
			<dt class="text-text-3"><label for="i-status">Status</label></dt>
			<dd><select id="i-status" bind:value={f.status} class={sel}><option value="open">Open</option><option value="planned">Planned</option><option value="archived">Archived</option></select></dd>
		</dl>
		<div class="flex flex-col gap-1.5">
			<label for="i-refs" class="font-mono text-label tracking-label text-text-3 uppercase">References</label>
			<textarea id="i-refs" bind:value={f.refs} rows="3" placeholder="One link per line" class={['w-full rounded-sm border bg-surface px-2.5 py-2 font-mono text-caption outline-none focus:border-accent', errors.refs ? 'border-danger' : 'border-border']}></textarea>
			{#if errors.refs}<p class="text-caption text-danger">{errors.refs}</p>{/if}
		</div>
	</div>
	{#snippet footer()}
		{#if confirmDelete}
			<span class="text-caption text-text-2">Delete this idea?</span>
			<Button variant="danger" label="Delete" onclick={async () => { await api('DELETE', `/api/ideas/${ui.idea!.id}`, undefined, 'Deleted'); close(); }} />
			<Button variant="ghost" label="Keep" onclick={() => (confirmDelete = false)} />
		{:else}
			<Button variant="ghost-danger" label="Delete" onclick={() => (confirmDelete = true)} />
			{#if f.status === 'open'}<Button variant="secondary" label="Schedule it" onclick={schedule} />{/if}
		{/if}
		<span class="flex-1"></span>
		<Button variant="ghost" label="Cancel" onclick={close} />
		<Button label="Save" onclick={save} />
	{/snippet}
</Peek>
