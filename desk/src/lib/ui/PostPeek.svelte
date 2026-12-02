<script lang="ts">
	import { page } from '$app/state';
	import { replaceState } from '$app/navigation';
	import { ExternalLink } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { fmtDate, today as jakartaToday } from '$lib/domain/dates';
	import { postState } from '$lib/domain/schedule';
	import { FORMATS, PILLARS, PLATFORMS, type Post } from '$lib/domain/types';
	import Peek from './Peek.svelte';
	import Pill from './Pill.svelte';
	import { api, FieldErrors, ui } from './client.svelte';
	import { memberName, STATE_TEXT, STATE_TONE, TBD, timeAgo, type Workspace } from './ws';

	const ws = $derived(page.data.ws as Workspace);
	const blank = () => ({
		title: '', account: 'personal' as 'nomi' | 'personal', ownerId: '' as string | number, platform: 'Instagram', format: 'Reel', pillar: '', status: 'scheduled',
		date: jakartaToday(), time: '', driveUrl: '', postUrl: '', caption: '', refs: '', ideaId: null as number | null,
		views: '', likes: '', comments: '', shares: '', saves: '',
	});
	let f = $state(blank());
	let errors = $state<Record<string, string>>({});
	let saving = $state(false);
	let confirmDelete = $state(false);
	let current = $state<Post | null>(null);

	$effect.pre(() => {
		const p = ui.peek;
		if (!p) return;
		const src = { ...(p.post ?? {}), ...p.preset } as Partial<Post>;
		const s = src.stats ?? {};
		const b = blank();
		f = {
			...b,
			...Object.fromEntries(Object.entries(src).filter(([k, v]) => k in b && v != null && typeof v !== 'object')),
			ownerId: src.ownerId ?? '',
			title: src.title === TBD ? '' : (src.title ?? ''),
			refs: (src.refs ?? []).join('\n'),
			ideaId: src.ideaId ?? null,
			views: s.views?.toString() ?? '', likes: s.likes?.toString() ?? '', comments: s.comments?.toString() ?? '', shares: s.shares?.toString() ?? '', saves: s.saves?.toString() ?? '',
		} as typeof b;
		current = p.post;
		errors = {};
		confirmDelete = false;
	});

	const formats = $derived(FORMATS[f.platform] ?? ['Post']);
	$effect(() => {
		if (!formats.includes(f.format)) f.format = formats[0];
	});
	const isNew = $derived(!current);
	const tbdSlot = $derived(current?.title === TBD);

	function close() {
		ui.peek = null;
		if (page.url.searchParams.has('post')) {
			const u = new URL(page.url);
			u.searchParams.delete('post');
			replaceState(u, {});
		}
	}
	async function save(extra: Partial<typeof f> = {}) {
		Object.assign(f, extra);
		saving = true;
		errors = {};
		const payload = {
			...f,
			title: f.title.trim() || (tbdSlot ? TBD : ''),
			ownerId: f.ownerId === '' ? null : Number(f.ownerId),
			refs: f.refs.split('\n'),
			stats: { views: f.views, likes: f.likes, comments: f.comments, shares: f.shares, saves: f.saves },
		};
		try {
			if (isNew) await api('POST', '/api/posts', payload, 'Added to the calendar');
			else await api('PUT', `/api/posts/${current!.id}`, payload, 'Saved');
			close();
		} catch (e) {
			if (e instanceof FieldErrors) errors = e.errors;
		} finally {
			saving = false;
		}
	}
	async function remove() {
		await api('DELETE', `/api/posts/${current!.id}`, undefined, 'Deleted');
		close();
	}
	const inputCls = 'h-8 min-w-0 rounded-xs border border-transparent bg-transparent px-2 text-ui text-text outline-none hover:bg-surface-2 focus:border-accent focus:bg-surface';
	const errCls = 'border-danger!';
	const people = $derived(ws.members.filter((m) => m.active));
</script>

<Peek open={!!ui.peek} title={isNew ? 'New post' : 'Edit post'} onclose={close}>
	{#snippet meta()}
		{#if current}
			{@const st = postState(current, ws.today)}
			<Pill tone={STATE_TONE[st]} label={STATE_TEXT[st]} />
			<span class="truncate">Updated {timeAgo(current.updatedAt)}{current.createdBy ? ` · added by ${memberName(ws, current.createdBy)}` : ''}</span>
		{:else}<span>New post</span>{/if}
	{/snippet}

	<form id="post-form" onsubmit={(e) => { e.preventDefault(); save(); }} class="flex flex-col gap-5">
		<div>
			<label for="p-title" class="sr-only">Title</label>
			<input id="p-title" bind:value={f.title} placeholder={tbdSlot ? 'What’s the topic for this @nomibuild slot?' : 'Untitled post'}
				class={['w-full bg-transparent text-heading font-semibold text-text outline-none placeholder:text-text-3', errors.title && 'placeholder:text-danger']} />
			{#if errors.title}<p class="mt-1 text-caption text-danger">{errors.title}</p>{/if}
		</div>

		<dl class="grid grid-cols-[112px_minmax(0,1fr)] items-center gap-x-2 gap-y-0.5 text-ui">
			<dt class="text-text-3">Account</dt>
			<dd class="flex gap-1 px-1 py-1">
				{#each [['nomi', '@nomibuild'], ['personal', 'Personal']] as [k, l] (k)}
					<button type="button" onclick={() => (f.account = k as 'nomi')} aria-pressed={f.account === k}
						class={['h-6.5 rounded-xs border px-2.5 text-ui', f.account === k ? 'border-text bg-text text-bg' : 'border-border-strong text-text-2 hover:text-text']}>{l}</button>
				{/each}
			</dd>
			<dt class="text-text-3"><label for="p-owner">{f.account === 'nomi' ? 'Responsible' : 'Whose account'}</label></dt>
			<dd>
				<select id="p-owner" bind:value={f.ownerId} class={[inputCls, 'w-full', errors.ownerId && errCls]}>
					<option value="">{f.account === 'nomi' ? 'Unassigned' : 'Choose…'}</option>
					{#each people as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
				</select>
				{#if errors.ownerId}<p class="px-2 text-caption text-danger">{errors.ownerId}</p>{/if}
			</dd>
			<dt class="text-text-3"><label for="p-status">Status</label></dt>
			<dd><select id="p-status" bind:value={f.status} class={[inputCls, 'w-full']}><option value="draft">Draft</option><option value="scheduled">Scheduled</option><option value="posted">Posted</option></select></dd>
			<dt class="text-text-3"><label for="p-date">Date</label></dt>
			<dd class="flex gap-1">
				<input id="p-date" type="date" bind:value={f.date} class={[inputCls, 'min-w-0 flex-1', errors.date && errCls]} />
				<label for="p-time" class="sr-only">Time</label>
				<input id="p-time" type="time" bind:value={f.time} class={[inputCls, 'w-28 shrink-0']} />
			</dd>
			<dt class="text-text-3"><label for="p-platform">Platform</label></dt>
			<dd class="flex gap-1">
				<select id="p-platform" bind:value={f.platform} class={[inputCls, 'min-w-0 flex-1']}>{#each PLATFORMS as p (p)}<option>{p}</option>{/each}</select>
				<label for="p-format" class="sr-only">Format</label>
				<select id="p-format" bind:value={f.format} class={[inputCls, 'w-32 shrink-0']}>{#each formats as x (x)}<option>{x}</option>{/each}</select>
			</dd>
			<dt class="text-text-3"><label for="p-pillar">Pillar</label></dt>
			<dd><select id="p-pillar" bind:value={f.pillar} class={[inputCls, 'w-full']}><option value="">—</option>{#each PILLARS as p (p)}<option>{p}</option>{/each}</select></dd>
			<dt class="text-text-3"><label for="p-drive">Drive file</label></dt>
			<dd class="flex items-center gap-1">
				<input id="p-drive" type="url" bind:value={f.driveUrl} placeholder="https://drive.google.com/…" class={[inputCls, 'w-full font-mono text-caption', errors.driveUrl && errCls]} />
				{#if f.driveUrl.startsWith('https://')}<a href={f.driveUrl} target="_blank" rel="noopener" class="inline-flex text-text-3 hover:text-text" aria-label="Open the Drive file"><ExternalLink size={14} strokeWidth={1.5} /></a>{/if}
			</dd>
			{#if errors.driveUrl}<dt></dt><dd class="px-2 text-caption text-danger">{errors.driveUrl}</dd>{/if}
			<dt class="text-text-3"><label for="p-url">Live post</label></dt>
			<dd class="flex items-center gap-1">
				<input id="p-url" type="url" bind:value={f.postUrl} placeholder="Link once it’s up" class={[inputCls, 'w-full font-mono text-caption', errors.postUrl && errCls]} />
				{#if f.postUrl.startsWith('https://')}<a href={f.postUrl} target="_blank" rel="noopener" class="inline-flex text-text-3 hover:text-text" aria-label="Open the live post"><ExternalLink size={14} strokeWidth={1.5} /></a>{/if}
			</dd>
			{#if errors.postUrl}<dt></dt><dd class="px-2 text-caption text-danger">{errors.postUrl}</dd>{/if}
		</dl>

		<div class="flex flex-col gap-1.5">
			<label for="p-caption" class="font-mono text-label tracking-label text-text-3 uppercase">Caption & notes</label>
			<textarea id="p-caption" bind:value={f.caption} rows="4" placeholder="Hook, script, caption, hashtags…" class="w-full resize-y rounded-sm border border-border bg-surface px-2.5 py-2 text-ui leading-normal outline-none focus:border-accent"></textarea>
		</div>
		<div class="flex flex-col gap-1.5">
			<label for="p-refs" class="font-mono text-label tracking-label text-text-3 uppercase">References</label>
			<textarea id="p-refs" bind:value={f.refs} rows="2" placeholder="One link per line" class={['w-full resize-y rounded-sm border bg-surface px-2.5 py-2 font-mono text-caption outline-none focus:border-accent', errors.refs ? 'border-danger' : 'border-border']}></textarea>
			{#if errors.refs}<p class="text-caption text-danger">{errors.refs}</p>{/if}
		</div>

		<div class="flex flex-col gap-2 border-t border-border pt-4">
			<div class="flex items-baseline justify-between">
				<span class="font-mono text-label tracking-label text-text-3 uppercase">Performance</span>
				<span class="text-caption text-text-3">{current?.statsAt ? `Updated ${fmtDate(current.statsAt.slice(0, 10))}` : 'From the platform’s insights, after posting'}</span>
			</div>
			<div class="grid grid-cols-5 gap-2 max-sm:grid-cols-3">
				{#each [['views', 'Views'], ['likes', 'Likes'], ['comments', 'Comments'], ['shares', 'Shares'], ['saves', 'Saves']] as [k, l] (k)}
					<label class="flex min-w-0 flex-col gap-1">
						<span class="text-caption text-text-3">{l}</span>
						<input type="number" min="0" inputmode="numeric" bind:value={f[k as 'views']} class="h-8 w-full min-w-0 rounded-xs border border-border bg-surface px-2 font-mono text-ui outline-none focus:border-accent" />
					</label>
				{/each}
			</div>
		</div>
	</form>

	{#snippet footer()}
		{#if !isNew}
			{#if confirmDelete}
				<span class="text-caption text-text-2">Delete for everyone?</span>
				<Button variant="danger" label="Delete" onclick={remove} />
				<Button variant="ghost" label="Keep" onclick={() => (confirmDelete = false)} />
			{:else}
				<Button variant="ghost-danger" label="Delete" onclick={() => (confirmDelete = true)} />
				{#if current?.status !== 'posted'}<Button variant="secondary" label="Mark posted" onclick={() => save({ status: 'posted', date: f.date && f.date <= ws.today ? f.date : ws.today })} />{/if}
			{/if}
		{/if}
		<span class="flex-1"></span>
		<Button variant="ghost" label="Cancel" onclick={close} />
		<Button label={isNew ? 'Add post' : 'Save'} loading={saving} disabled={saving} onclick={() => save()} />
	{/snippet}
</Peek>
