<script lang="ts">
	import { page } from '$app/state';
	import Button from '$ds/actions/Button.svelte';
	import Peek from './Peek.svelte';
	import { api, FieldErrors, ui } from './client.svelte';
	import type { Workspace } from './ws';

	const ws = $derived(page.data.ws as Workspace);
	const AREAS = [['launch', 'Launch gates'], ['content', 'Content & social'], ['tools', 'Tools & spend'], ['ops', 'Legal & operations']];
	let f = $state({ title: '', area: 'content', owner: 'Unassigned', status: 'todo', due: '', notes: '' });
	let errors = $state<Record<string, string>>({});
	let confirmDelete = $state(false);
	const item = $derived(ui.item?.item ?? null);
	const owners = $derived([...new Set([...ws.members.map((m) => m.name), 'All founders', 'Unassigned', ...ws.items.map((i) => i.owner)])]);

	$effect.pre(() => {
		if (!ui.item) return;
		const i = ui.item.item;
		f = i ? { title: i.title, area: i.area, owner: i.owner, status: i.status, due: i.due ?? '', notes: i.notes } : { title: '', area: 'content', owner: 'Unassigned', status: 'todo', due: '', notes: '' };
		errors = {};
		confirmDelete = false;
	});
	const close = () => (ui.item = null);
	async function save() {
		try {
			if (item) await api('PATCH', `/api/items/${item.id}`, f, 'Saved');
			else await api('POST', '/api/items', f, 'Added to the plan');
			close();
		} catch (e) {
			if (e instanceof FieldErrors) errors = e.errors;
		}
	}
	const sel = 'h-8 w-full rounded-xs border border-transparent bg-transparent px-2 text-ui outline-none hover:bg-surface-2 focus:border-accent focus:bg-surface';
	const src = $derived(item?.source != null && ws.settings.meetingUrl ? `${ws.settings.meetingUrl}?timestamp=${item.source}` : null);
</script>

<Peek open={!!ui.item} title={item ? 'Plan item' : 'New plan item'} onclose={close}>
	{#snippet meta()}<span>{item ? 'Plan item' : 'New plan item'}</span>{#if src}<a href={src} target="_blank" rel="noopener" class="underline decoration-border-strong hover:text-text">From the GTM meeting</a>{/if}{/snippet}
	<div class="flex flex-col gap-4">
		<div>
			<label for="it-title" class="sr-only">Title</label>
			<input id="it-title" bind:value={f.title} placeholder="What needs to happen" class="w-full bg-transparent text-heading font-semibold outline-none placeholder:text-text-3" />
			{#if errors.title}<p class="mt-1 text-caption text-danger">{errors.title}</p>{/if}
		</div>
		<dl class="grid grid-cols-[112px_minmax(0,1fr)] items-center gap-x-2 gap-y-0.5 text-ui">
			<dt class="text-text-3"><label for="it-status">Status</label></dt>
			<dd><select id="it-status" bind:value={f.status} class={sel}><option value="todo">To do</option><option value="doing">Doing</option><option value="blocked">Blocked</option><option value="done">Done</option></select></dd>
			<dt class="text-text-3"><label for="it-owner">Owner</label></dt>
			<dd><select id="it-owner" bind:value={f.owner} class={sel}>{#each owners as o (o)}<option>{o}</option>{/each}</select></dd>
			<dt class="text-text-3"><label for="it-area">Area</label></dt>
			<dd><select id="it-area" bind:value={f.area} class={sel}>{#each AREAS as [k, l] (k)}<option value={k}>{l}</option>{/each}</select></dd>
			<dt class="text-text-3"><label for="it-due">Due</label></dt>
			<dd><input id="it-due" type="date" bind:value={f.due} class={sel} /></dd>
		</dl>
		<label for="it-notes" class="font-mono text-label tracking-label text-text-3 uppercase">Notes</label>
		<textarea id="it-notes" bind:value={f.notes} rows="5" class="-mt-2 w-full rounded-sm border border-border bg-surface px-2.5 py-2 text-ui leading-normal outline-none focus:border-accent"></textarea>
	</div>
	{#snippet footer()}
		{#if item}
			{#if confirmDelete}
				<span class="text-caption text-text-2">Delete for everyone?</span>
				<Button variant="danger" label="Delete" onclick={async () => { await api('DELETE', `/api/items/${item.id}`, undefined, 'Deleted'); close(); }} />
				<Button variant="ghost" label="Keep" onclick={() => (confirmDelete = false)} />
			{:else}<Button variant="ghost-danger" label="Delete" onclick={() => (confirmDelete = true)} />{/if}
		{/if}
		<span class="flex-1"></span>
		<Button variant="ghost" label="Cancel" onclick={close} />
		<Button label={item ? 'Save' : 'Add item'} onclick={save} />
	{/snippet}
</Peek>
