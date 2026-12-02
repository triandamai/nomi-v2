<script lang="ts">
	import { Plus } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import Dialog from '$ds/overlays/Dialog.svelte';
	import TextField from '$ds/inputs/TextField.svelte';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Select from '$lib/ui/Select.svelte';
	import { api, FieldErrors } from '$lib/ui/client.svelte';
	import { money } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	let open = $state(false);
	let f = $state({ item: '', forWho: '', qty: '1', unit: '', currency: 'IDR', period: 'month', paidBy: '', notes: '' });
	let errors = $state<Record<string, string>>({});
	let confirm = $state<number | null>(null);

	const totals = $derived.by(() => {
		const t = { IDR: { year: 0, once: 0 }, USD: { year: 0, once: 0 } };
		for (const b of ws.budget) {
			const total = b.qty * b.unit;
			if (b.period === 'month') t[b.currency].year += total * 12;
			else if (b.period === 'year') t[b.currency].year += total;
			else t[b.currency].once += total;
		}
		return t;
	});
	async function add() {
		try {
			await api('POST', '/api/budget', f, 'Line added');
			open = false;
			f = { item: '', forWho: '', qty: '1', unit: '', currency: 'IDR', period: 'month', paidBy: '', notes: '' };
		} catch (e) {
			if (e instanceof FieldErrors) errors = e.errors;
		}
	}
	const tone: Record<string, string> = { planned: 'bg-surface-2 text-text-2', bought: 'bg-surface-2 text-text', reimbursed: 'bg-accent-bg text-accent' };
	const PERIOD: Record<string, string> = { month: 'Monthly', year: 'Yearly', once: 'One-off' };
</script>

<PageHeader title="Budget" sub="Founders pay the first costs together. Every line is logged so it can be reimbursed later.">
	{#snippet actions()}<Button label="Add line" iconStart={Plus} onclick={() => ((errors = {}), (open = true))} />{/snippet}
</PageHeader>

<div class="mb-8 grid grid-cols-2 gap-px overflow-hidden rounded-md border border-border bg-border md:grid-cols-3">
	<div class="flex flex-col gap-1 bg-surface px-4 py-3.5"><span class="font-mono text-label tracking-label text-text-3 uppercase">Per year, IDR</span><span class="font-mono text-heading">{money(totals.IDR.year, 'IDR')}</span></div>
	<div class="flex flex-col gap-1 bg-surface px-4 py-3.5"><span class="font-mono text-label tracking-label text-text-3 uppercase">Per year, USD</span><span class="font-mono text-heading">{money(totals.USD.year, 'USD')}</span><span class="text-caption text-text-3">{money(totals.USD.year / 12, 'USD')} a month</span></div>
	<div class="flex flex-col gap-1 bg-surface px-4 py-3.5"><span class="font-mono text-label tracking-label text-text-3 uppercase">One-off</span><span class="font-mono text-heading">{money(totals.IDR.once, 'IDR')}</span>{#if totals.USD.once}<span class="text-caption text-text-3">+ {money(totals.USD.once, 'USD')}</span>{/if}</div>
</div>

<div class="overflow-x-auto rounded-md border border-border bg-surface">
	<table class="w-full min-w-180 text-ui">
		<thead><tr class="text-left font-mono text-label tracking-label text-text-3 uppercase"><th class="px-3 py-2 font-normal">Item</th><th class="px-3 py-2 font-normal">For</th><th class="px-3 py-2 text-right font-normal">Cost</th><th class="px-3 py-2 font-normal">Billing</th><th class="px-3 py-2 font-normal">Paid by</th><th class="px-3 py-2 font-normal">Status</th><th></th></tr></thead>
		<tbody>
			{#each ws.budget as b (b.id)}
				<tr class="border-t border-border">
					<td class="px-3 py-2.5"><span class="font-medium">{b.item}</span>{#if b.notes}<span class="block text-caption text-text-2">{b.notes}</span>{/if}</td>
					<td class="px-3 py-2.5 text-text-2">{b.forWho}</td>
					<td class="px-3 py-2.5 text-right font-mono whitespace-nowrap">{money(b.qty * b.unit, b.currency)}{#if b.qty > 1}<span class="block text-caption text-text-3">{b.qty} × {money(b.unit, b.currency)}</span>{/if}</td>
					<td class="px-3 py-2.5 text-text-2">{PERIOD[b.period]}</td>
					<td class="px-3 py-2.5 text-text-2">{b.paidBy || '—'}</td>
					<td class="px-3 py-2.5">
						<select aria-label="Status of {b.item}" value={b.status} onchange={(e) => api('PATCH', `/api/budget/${b.id}`, { status: (e.currentTarget as HTMLSelectElement).value })}
							class={['h-6.5 appearance-none rounded-xs px-2 font-mono text-label tracking-label uppercase outline-none', tone[b.status]]}><option value="planned">Planned</option><option value="bought">Bought</option><option value="reimbursed">Reimbursed</option></select>
					</td>
					<td class="px-3 py-2.5 text-right whitespace-nowrap">
						{#if confirm === b.id}
							<button type="button" class="text-caption text-danger" onclick={() => api('DELETE', `/api/budget/${b.id}`, undefined, 'Removed')}>Remove</button>
							<button type="button" class="ml-2 text-caption text-text-3" onclick={() => (confirm = null)}>Keep</button>
						{:else}<button type="button" class="text-caption text-text-3 hover:text-text" onclick={() => (confirm = b.id)}>Remove</button>{/if}
					</td>
				</tr>
			{:else}
				<tr><td colspan="7" class="px-3 py-10 text-center text-caption text-text-3">No costs logged yet.</td></tr>
			{/each}
		</tbody>
	</table>
</div>

<Dialog bind:open title="Add a cost" description="Subscriptions and one-off purchases the team pays for.">
	<div class="mt-2 flex flex-col gap-3">
		<TextField label="Item" bind:value={f.item} error={errors.item} placeholder="e.g. Canva Pro" />
		<TextField label="For" bind:value={f.forWho} placeholder="Who uses it" />
		<div class="grid grid-cols-2 gap-3">
			<TextField label="Quantity" bind:value={f.qty} error={errors.qty} />
			<TextField label="Unit price" bind:value={f.unit} error={errors.unit} mono />
			<Select label="Currency" bind:value={f.currency} options={[{ value: 'IDR', label: 'IDR' }, { value: 'USD', label: 'USD' }]} />
			<Select label="Billing" bind:value={f.period} options={[{ value: 'month', label: 'Monthly' }, { value: 'year', label: 'Yearly' }, { value: 'once', label: 'One-off' }]} />
		</div>
		<Select label="Paid by" bind:value={f.paidBy} options={[{ value: '', label: '—' }, ...ws.members.map((m) => ({ value: m.name, label: m.name })), { value: 'Founders (shared)', label: 'Founders (shared)' }]} />
	</div>
	{#snippet actions()}<Button variant="ghost" label="Cancel" onclick={() => (open = false)} /><Button label="Add line" onclick={add} />{/snippet}
</Dialog>
