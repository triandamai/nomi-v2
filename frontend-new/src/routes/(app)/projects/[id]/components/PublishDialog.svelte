<script lang="ts">
	import { untrack } from 'svelte';
	import { Check, TriangleAlert } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import { withTable, type CheckItem, type DataTable, type PublishAnswer, type PublishCheck } from '$lib/projects/publishCheck';
	import type { PublishData } from '$lib/projects/publishSteps';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import PublishProgress from './PublishProgress.svelte';
	import { sanitizeUiError } from '../panels/plainError';

	type Props = {
		open: boolean;
		name: string;
		address: string | null;
		newAddress: string;
		lastFailed: boolean;
		load: () => Promise<PublishCheck | null>;
		publish: (tables: string[]) => Promise<PublishAnswer>;
		running: { elapsed: string; preparing?: boolean; step?: string } | null;
		data?: PublishData;
		stopping: boolean;
		onstop: () => void;
		language: string;
		onclose: () => void;
	};
	let { open = $bindable(false), name, address, newAddress, lastFailed, load, publish, running, data = 'relay', stopping, onstop, language, onclose }: Props = $props();

	const SAFE: Record<CheckItem['id'], () => string> = {
		tables_locked: () => m.publish_check_tables(),
		no_secret_in_code: () => m.publish_check_secrets(),
		private_pages: () => m.publish_check_pages(),
	};
	const NOT_SAFE: Record<CheckItem['id'], () => string> = {
		tables_locked: () => m.publish_check_tables_open(),
		no_secret_in_code: () => m.publish_check_secrets_open(),
		private_pages: () => m.publish_check_pages_open(),
	};
	const WHY_NOT = { accounts: () => m.publish_cannot_accounts(), too_many: () => m.publish_cannot_too_many() };

	let check = $state.raw<PublishCheck | null>(null);
	let step = $state<'checking' | 'checked' | 'unknown' | 'fixing'>('checking');
	let chosen = $state<string[]>([]);
	let sending = $state(false);
	let refused = $state('');

	const busy = $derived(Boolean(running));
	const tables = $derived(check?.data.first_publish ? check.data.tables : []);
	const examples = $derived(check?.ready ? (check.example_pictures ?? 0) : 0);
	const rows = ({ rows: count }: DataTable) => (count === 1 ? m.publish_rows_one() : m.publish_rows({ count: new Intl.NumberFormat(language).format(count) }));

	async function look() {
		[step, refused, chosen] = ['checking', '', []];
		check = await load();
		step = check ? 'checked' : 'unknown';
		chosen = check?.data.tables.filter((table) => table.suggested).map((table) => table.name) ?? [];
	}

	$effect(() => {
		if (open && !busy) untrack(() => void look());
	});

	async function send() {
		[sending, refused] = [true, ''];
		const answer = await publish(check?.ready ? chosen : []);
		sending = false;
		if ('refused' in answer) refused = sanitizeUiError(answer.refused, m.action_failed());
		if (!('notSafe' in answer)) return;
		check = answer.notSafe;
		step = answer.fixing ? 'fixing' : 'checked';
		if (!answer.fixing) refused = m.publish_fix_refused();
	}

	function close() {
		open = false;
		onclose();
	}
</script>

<Dialog bind:open title={m.publish_title({ name })} subtitle={address ? m.publish_again_note() : m.publish_first_note()} size="md" {onclose}>
	{#if running}
		<PublishProgress title={m.publish_running()} elapsed={running.elapsed} step={running.step} preparing={running.preparing} {data} />
	{:else if step === 'fixing'}
		<p class="pd-text" role="status">{m.publish_fixing()}</p>
	{:else}
		<div class="pd-body">
			{#if lastFailed}
				<p class="pd-last">{address ? m.publish_failed_online() : m.publish_failed_nothing()}</p>
			{/if}

			<section>
				<h3>{m.publish_address()}</h3>
				<p class="pd-text">{address ?? newAddress}</p>
				{#if !address}<p class="pd-note">{m.publish_address_later()}</p>{/if}
			</section>

			{#if step === 'checking'}
				<section role="status" aria-label={m.publish_checking()}>
					<h3>{m.publish_check()}</h3>
					<div class="pd-waiting"><Skeleton height="20px" /><Skeleton height="20px" /></div>
				</section>
			{:else if step === 'unknown'}
				<section>
					<h3>{m.publish_check()}</h3>
					<p class="pd-text" role="status">{m.publish_check_failed()}</p>
				</section>
			{:else if check?.items.length}
				<section>
					<h3>{m.publish_check()}</h3>
					<ul>
						{#each check.items as item (item.id)}
							<li data-ok={item.ok}>
								<span class="pd-mark"><Icon icon={item.ok ? Check : TriangleAlert} size={16} /></span>
								<div>
									<p class="pd-text">{(item.ok ? SAFE : NOT_SAFE)[item.id]()}</p>
									{#each item.detail?.split('\n') ?? [] as line (line)}<p class="pd-note">{line}</p>{/each}
								</div>
							</li>
						{/each}
					</ul>
				</section>
			{/if}

			{#if check?.ready && check.data.first_publish && tables.length}
				<section>
					<h3>{m.publish_bring()}</h3>
					<div class="pd-tables">
						{#each tables as table (table.name)}
							<div class="pd-table">
								<Checkbox
									class="pd-tick"
									label={table.name.replaceAll('_', ' ')}
									checked={chosen.includes(table.name)}
									disabled={table.cannot !== null}
									onchange={(on) => (chosen = withTable(chosen, table.name, on, tables))}
								/>
								<span class="pd-rows">{table.cannot ? WHY_NOT[table.cannot]() : rows(table)}</span>
							</div>
						{/each}
					</div>
					<p class="pd-note">{m.publish_bring_note()}</p>
				</section>
			{:else if check?.ready && !check.data.first_publish}
				<section>
					<h3>{m.publish_data()}</h3>
					<p class="pd-text">{m.publish_data_same()}</p>
				</section>
			{/if}

			{#if examples}
				<section>
					<h3>{m.publish_pictures()}</h3>
					<p class="pd-text">{examples === 1 ? m.publish_pictures_examples_one() : m.publish_pictures_examples({ count: String(examples) })}</p>
					<p class="pd-note">{m.publish_pictures_note()}</p>
				</section>
			{/if}

			{#if refused}<p class="pd-refused" role="alert">{refused}</p>{/if}
		</div>
	{/if}

	{#snippet footer()}
		<div class="pd-foot">
			{#if running?.preparing}
				<Button onclick={close}>{m.action_close()}</Button>
			{:else if running}
				<Button variant="danger" loading={stopping} onclick={onstop}>{m.publish_stop()}</Button>
			{:else if step === 'fixing'}
				<Button onclick={close}>{m.publish_see_chat()}</Button>
			{:else if step === 'unknown'}
				<Button onclick={() => void look()}>{m.publish_check_again()}</Button>
			{:else}
				<Button variant="primary" disabled={step === 'checking'} loading={sending} onclick={() => void send()}>{check && !check.ready ? m.publish_fix() : m.ws_publish()}</Button>
			{/if}
		</div>
	{/snippet}
</Dialog>

<style>
	.pd-body {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	section + section {
		padding-top: 16px;
		border-top: 1px solid var(--nv-border);
	}

	h3 {
		margin: 0 0 4px;
		font-size: 12px;
		font-weight: 400;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	p {
		margin: 0;
		text-wrap: pretty;
	}

	.pd-text {
		font-size: 14px;
		line-height: 1.45;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.pd-note,
	.pd-last {
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.pd-last {
		padding: 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
	}

	.pd-refused {
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-danger);
	}

	.pd-waiting,
	ul {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		align-items: flex-start;
		gap: 8px;
	}

	li > div {
		min-width: 0;
		flex: 1;
	}

	.pd-mark {
		display: flex;
		flex-shrink: 0;
		padding-top: 2px;
		color: var(--nv-accent);
	}

	li[data-ok='false'] .pd-mark {
		color: var(--nv-warn);
	}

	.pd-tables {
		margin-bottom: 4px;
	}

	.pd-table {
		display: flex;
		min-height: 36px;
		align-items: center;
		gap: 12px;
	}

	.pd-table :global(.pd-tick) {
		min-width: 0;
		flex: 1;
	}

	.pd-rows {
		flex-shrink: 0;
		max-width: 55%;
		font-size: 14px;
		font-variant-numeric: tabular-nums;
		text-align: end;
		color: var(--nv-text-3);
	}

	.pd-foot {
		display: flex;
		width: 100%;
		justify-content: flex-end;
	}

	@media (max-width: 640px), (pointer: coarse) {
		.pd-table {
			min-height: 44px;
		}

		.pd-table :global(.pd-tick) {
			min-height: 44px;
		}

		.pd-foot :global(button) {
			min-height: 44px;
		}
	}

	@media (max-width: 640px) {
		.pd-foot :global(button) {
			width: 100%;
		}
	}
</style>
