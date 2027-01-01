<script lang="ts">
	import { AlertTriangle, ArrowDown, ArrowUp, ArrowUpDown, Check, Image as ImageIcon, Plus } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { goto, invalidateAll } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import { can } from '$lib/admin/access';
	import type { AdminModel, PictureTest, Problem } from '$lib/admin/api';
	import ConsolePage from '$lib/admin/ui/ConsolePage.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Card from '$lib/ui/primitives/Card.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';

	type SortKey = 'name' | 'provider';
	type NoteTone = 'ok' | 'warn' | 'danger';

	let { data, form } = $props();

	const canWrite = $derived(can(data.access, 'models', 'write'));
	const canManage = $derived(can(data.access, 'models', 'manage'));
	const models = $derived(data.models.ok ? data.models.data : []);
	const current = $derived({
		default: models.find((model) => model.is_default)?.id ?? '',
		files: models.find((model) => model.is_files_model)?.id ?? '',
		coding: models.find((model) => model.is_coding_model)?.id ?? '',
		design: models.find((model) => model.is_design_model)?.id ?? '',
		designPictures: models.find((model) => model.is_design_pictures_model)?.id ?? '',
	});
	const choices = $derived(models.filter((model) => model.enabled).map((model) => ({ value: model.id, label: model.label })));
	const optional = $derived([{ value: '', label: m.admin_models_none() }, ...choices]);
	const designChoices = $derived([{ value: '', label: m.admin_models_design_same() }, ...choices]);
	const pictureChoices = $derived([{ value: '', label: m.admin_models_design_pictures_same() }, ...choices]);

	type Role = keyof typeof current;
	let edits = $state<Partial<Record<Role, string>>>({});
	const picked = $derived({ ...current, ...edits });
	const choose = (role: Role) => (value: string) => (edits[role] = value);
	const seesPictures = (id: string) => models.find((model) => model.id === id)?.media_support.includes('image') ?? false;
	const reader = $derived(models.find((model) => model.id === (picked.designPictures || picked.files)));
	const pictureWarning = $derived.by(() => {
		if (seesPictures(picked.design || picked.default)) return null;
		if (!reader) return m.admin_models_design_blind();
		return seesPictures(reader.id) ? null : m.admin_models_design_pictures_cannot({ model: reader.label });
	});

	let saving = $state(false);
	let testing = $state(false);
	let rolesForm = $state<HTMLFormElement>();
	let testButton = $state<HTMLButtonElement>();

	const PICTURE_NOTES: Record<PictureTest['result'], { tone: NoteTone; text: () => string }> = {
		reads: { tone: 'ok', text: m.admin_models_picture_reads },
		cannot_read: { tone: 'warn', text: m.admin_models_picture_cannot_read },
		no_answer: { tone: 'warn', text: m.admin_models_picture_no_answer },
		connection_cannot_send: { tone: 'warn', text: m.admin_models_picture_connection },
		failed: { tone: 'danger', text: m.admin_models_picture_failed },
	};
	const pictureNote = $derived.by(() => {
		if (testing || form?.action !== 'testPicture') return null;
		if (!form.ok) return { tone: 'danger' as const, text: m.admin_models_picture_failed() };
		const { result } = form.data as PictureTest;
		return { tone: PICTURE_NOTES[result].tone, text: PICTURE_NOTES[result].text() };
	});
	const rolesSaved = $derived(!saving && form?.action === 'roles' && form.ok);
	const rolesProblem = $derived(!saving && form?.action === 'roles' && !form.ok ? form.problem : null);
	const switchProblem = $derived(form?.action === 'enable' && !form.ok ? form.problem : null);

	let deleting = $state<AdminModel | null>(null);
	let confirmOpen = $state(false);
	let deleteForm = $state<HTMLFormElement>();
	const deleteProblem = $derived(form?.action === 'delete' && !form.ok ? form.problem : null);

	function reason(problem: Problem | undefined): string | undefined {
		if (!problem) return undefined;
		return problem.status === 503 && !problem.message ? m.admin_unreachable() : problem.message || undefined;
	}

	let sortKey = $state<SortKey | null>(null);
	let ascending = $state(true);
	const SORT_VALUE: Record<SortKey, (row: AdminModel) => string> = {
		name: (row) => row.label,
		provider: (row) => row.connection_label ?? row.provider,
	};
	const rows = $derived.by(() => {
		if (!sortKey) return models;
		const value = SORT_VALUE[sortKey];
		return [...models].sort((a, b) => value(a).localeCompare(value(b)) * (ascending ? 1 : -1));
	});
	function sortBy(key: SortKey) {
		ascending = sortKey === key ? !ascending : true;
		sortKey = key;
	}

	const price = new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD', maximumFractionDigits: 4 });
	const usd = (value: number | null) => (value === null ? '—' : price.format(value));
</script>

{#snippet note(tone: NoteTone, text: string)}
	<span class="am-note" data-tone={tone}>
		<Icon icon={tone === 'ok' ? Check : AlertTriangle} size={14} />
		<span>{text}</span>
	</span>
{/snippet}

{#snippet sortable(key: SortKey, label: string, extra = '')}
	<th scope="col" class={extra} aria-sort={sortKey === key ? (ascending ? 'ascending' : 'descending') : 'none'}>
		<button type="button" class="am-sort" onclick={() => sortBy(key)}>
			<span>{label}</span>
			<Icon icon={sortKey === key ? (ascending ? ArrowUp : ArrowDown) : ArrowUpDown} size={12} />
		</button>
	</th>
{/snippet}

{#snippet addModel()}
	{#if canWrite && models.length > 0}
		<Button variant="secondary" href="/admin/models/new">
			<Icon icon={Plus} size={14} />
			<span>{m.admin_models_add()}</span>
		</Button>
	{/if}
{/snippet}

<ConsolePage theme={data.theme} title={m.admin_page_models()} actions={addModel}>
	{#if !data.models.ok}
		<StateBanner
			kind="error"
			title={m.admin_models_failed()}
			detail={m.admin_unreachable()}
			actionLabel={m.admin_retry()}
			onAction={() => void invalidateAll()}
		/>
	{:else if models.length === 0}
		<StateBanner
			kind="empty"
			title={m.admin_models_empty_title()}
			detail={m.admin_models_empty_body()}
			actionLabel={canWrite ? m.admin_models_add() : undefined}
			onAction={() => void goto('/admin/models/new')}
		/>
	{:else}
		{#if canWrite}
			<form
				bind:this={rolesForm}
				method="POST"
				action="?/roles"
				use:enhance={({ action }) => {
					testing = action.search === '?/testPicture';
					saving = !testing;
					return async ({ result, update }) => {
						await update({ reset: false, invalidateAll: saving });
						if (saving && result.type === 'success') edits = {};
						if (saving && result.type === 'failure') await invalidateAll();
						testing = false;
						saving = false;
					};
				}}
			>
				<button bind:this={testButton} type="submit" formaction="?/testPicture" hidden tabindex="-1" aria-hidden="true"></button>
				<input type="hidden" name="was_default" value={current.default} />
				<input type="hidden" name="was_files" value={current.files} />
				<input type="hidden" name="was_coding" value={current.coding} />
				<input type="hidden" name="was_design" value={current.design} />
				<input type="hidden" name="was_design_pictures" value={current.designPictures} />

				<Card padding="none">
					<section class="am-group" aria-label={m.admin_models_roles()}>
						<div class="am-fields" data-columns="3">
							<Select label={m.admin_models_default()} name="default_id" value={picked.default} onchange={choose('default')} options={choices} />
							<Select label={m.admin_models_files()} name="files_id" value={picked.files} onchange={choose('files')} options={optional} />
							<Select label={m.admin_models_coding()} name="coding_id" value={picked.coding} onchange={choose('coding')} options={optional} />
						</div>
					</section>

					<section class="am-group" aria-labelledby="am-sora">
						<div class="am-head">
							<Mascot agent="sora" size={32} live mood={testing ? 'thinking' : 'idle'} />
							<div class="am-copy">
								<h2 id="am-sora" class="am-title">{m.admin_models_sora()}</h2>
								<p class="am-hint">{m.admin_models_sora_desc()}</p>
							</div>
						</div>
						<div class="am-fields" data-columns="2">
							<Select label={m.admin_models_design()} name="design_id" value={picked.design} onchange={choose('design')} options={designChoices} />
							<Select label={m.admin_models_design_pictures()} name="design_pictures_id" value={picked.designPictures} onchange={choose('designPictures')} options={pictureChoices} />
						</div>
						{#if pictureWarning}{@render note('warn', pictureWarning)}{/if}
						{#if reader}
							<div class="am-test">
								<Button size="sm" loading={testing} onclick={() => rolesForm?.requestSubmit(testButton)}>
									{#if !testing}<Icon icon={ImageIcon} size={14} />{/if}
									<span>{m.admin_models_picture_test({ model: reader.label })}</span>
								</Button>
								<div role="status">{#if pictureNote}{@render note(pictureNote.tone, pictureNote.text)}{/if}</div>
							</div>
						{/if}
					</section>

					{#if rolesProblem}
						<div class="am-group">
							<StateBanner kind="error" title={m.admin_models_roles_failed()} detail={reason(rolesProblem)} />
						</div>
					{/if}

					<footer class="am-foot">
						<div role="status">{#if rolesSaved}{@render note('ok', m.admin_models_roles_saved())}{/if}</div>
						<Button variant="primary" type="submit" loading={saving} class="am-save">
							<span>{m.admin_save()}</span>
						</Button>
					</footer>
				</Card>
			</form>
		{/if}

		{#if switchProblem}
			<StateBanner kind="error" title={m.admin_model_enable_failed()} detail={reason(switchProblem)} />
		{/if}
		{#if deleteProblem}
			<StateBanner kind="error" title={m.admin_model_delete_failed()} detail={reason(deleteProblem)} />
		{/if}

		<Card padding="none" class="am-list">
			<table class="am-table" aria-label={m.admin_models_table()}>
				<thead>
					<tr>
						{@render sortable('name', m.admin_col_name())}
						{@render sortable('provider', m.admin_col_provider(), 'am-wide')}
						<th scope="col" class="am-wide am-num">{m.admin_col_price_mtok()}</th>
						<th scope="col">{m.admin_col_roles()}</th>
						<th scope="col"><span class="am-sr">{m.admin_col_on()}</span></th>
					</tr>
				</thead>
				<tbody>
					{#each rows as row (row.id)}
						<tr data-off={row.enabled ? undefined : 'true'}>
							<td>
								<a class="am-name" href="/admin/models/{row.id}">{row.label}</a>
								<span class="am-id">{row.model_id}</span>
							</td>
							<td class="am-wide">
								<span class="am-provider">
									<span>{row.connection_label ?? row.provider}</span>
									{#if !row.connection_id}<Badge>{m.admin_model_own_key()}</Badge>{/if}
								</span>
							</td>
							<td class="am-wide am-num">{usd(row.input_usd_per_mtok)} / {usd(row.output_usd_per_mtok)}</td>
							<td>
								<span class="am-roles">
									{#if !row.enabled}<Badge>{m.admin_model_off()}</Badge>{/if}
									{#if row.is_default}<Badge tone="accent">{m.admin_model_role_default()}</Badge>{/if}
									{#if row.is_files_model}<Badge>{m.admin_model_role_files()}</Badge>{/if}
									{#if row.is_coding_model}<Badge>{m.admin_model_role_coding()}</Badge>{/if}
									{#if row.is_design_model}<Badge>{m.admin_model_role_design()}</Badge>{/if}
									{#if row.is_design_pictures_model}<Badge>{m.admin_model_role_design_pictures()}</Badge>{/if}
								</span>
							</td>
							<td class="am-num">
								<span class="am-acts">
								{#if canWrite}
									<form method="POST" action="?/enable" use:enhance>
										<input type="hidden" name="id" value={row.id} />
										<input type="hidden" name="enabled" value={row.enabled ? '' : 'on'} />
										<Button
											variant="ghost"
											size="sm"
											type="submit"
											ariaLabel={row.enabled ? m.admin_model_turn_off({ model: row.label }) : m.admin_model_turn_on({ model: row.label })}
										>
											<span>{row.enabled ? m.admin_model_switch_off() : m.admin_model_switch_on()}</span>
										</Button>
									</form>
								{/if}
								{#if canManage}
									<Button variant="ghost" size="sm" ariaLabel={m.admin_model_delete_row({ model: row.label })} onclick={() => ((deleting = row), (confirmOpen = true))}>
										<span>{m.admin_model_delete_short()}</span>
									</Button>
								{/if}
								</span>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</Card>
	{/if}
</ConsolePage>

{#if canManage}
	<form bind:this={deleteForm} method="POST" action="?/delete" hidden use:enhance>
		<input type="hidden" name="id" value={deleting?.id ?? ''} />
	</form>
	<ConfirmDialog
		bind:open={confirmOpen}
		title={m.admin_model_delete_title({ model: deleting?.label ?? '' })}
		body={deleting?.is_default ? m.admin_model_delete_body_default() : m.admin_model_delete_body()}
		confirmLabel={m.admin_model_delete()}
		cancelLabel={m.admin_cancel()}
		onconfirm={() => {
			confirmOpen = false;
			deleteForm?.requestSubmit();
		}}
	/>
{/if}

<style>
	.am-group {
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding: 16px;
	}

	.am-group + .am-group {
		border-top: 1px solid var(--nv-border);
	}

	.am-fields {
		display: grid;
		gap: 16px;
	}

	.am-head {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.am-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.am-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium);
		line-height: 1.45;
	}

	.am-hint {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.am-test,
	.am-foot {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 12px;
	}

	.am-test,
	.am-foot {
		position: relative;
	}

	.am-test > [role='status']:empty,
	.am-foot > [role='status']:empty {
		position: absolute;
	}

	.am-foot {
		padding: 12px 16px;
		border-top: 1px solid var(--nv-border);
		border-radius: 0 0 var(--nv-r-lg) var(--nv-r-lg);
		background: var(--nv-rail);
	}

	.am-foot :global(.am-save) {
		margin-inline-start: auto;
	}

	.am-note {
		display: inline-flex;
		align-items: flex-start;
		gap: 8px;
		font-size: var(--nv-text-meta);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.am-note :global(svg) {
		flex-shrink: 0;
		margin-top: 2px;
	}

	.am-note[data-tone='ok'] :global(svg) {
		color: var(--nv-accent-text);
	}

	.am-note[data-tone='warn'] :global(svg) {
		color: var(--nv-warn);
	}

	.am-note[data-tone='danger'] :global(svg) {
		color: var(--nv-danger);
	}

	:global(.am-list) {
		overflow: hidden;
	}

	.am-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--nv-text-body);
	}

	.am-table th {
		padding: 8px 16px;
		background: var(--nv-rail);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text-2);
		text-align: start;
		white-space: nowrap;
	}

	.am-table td {
		padding: 12px 16px;
		border-top: 1px solid var(--nv-border);
		overflow-wrap: anywhere;
	}

	.am-table .am-num {
		font-variant-numeric: tabular-nums;
		text-align: end;
		white-space: nowrap;
	}

	tr[data-off='true'] .am-name,
	tr[data-off='true'] .am-wide {
		color: var(--nv-text-2);
	}

	.am-name {
		display: block;
		border-radius: var(--nv-r-xs);
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
		text-decoration: none;
	}

	.am-id {
		display: block;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.am-acts {
		display: inline-flex;
		align-items: center;
		justify-content: flex-end;
		gap: 4px;
	}

	.am-provider,
	.am-roles {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 4px 8px;
	}

	.am-sort {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		min-height: 24px;
		padding: 0;
		border: none;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: inherit;
		font: inherit;
		cursor: pointer;
		user-select: none;
		touch-action: manipulation;
	}

	.am-name:focus-visible,
	.am-sort:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.am-sr {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	@media (hover: hover) and (pointer: fine) {
		.am-name:hover {
			text-decoration: underline;
			text-underline-offset: 4px;
		}

		.am-sort:hover {
			color: var(--nv-text);
		}
	}

	@container console-page (min-width: 640px) {
		.am-fields[data-columns='2'] {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.am-fields[data-columns='3'] {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}
	}

	@container console-page (max-width: 719px) {
		.am-wide {
			display: none;
		}
	}

	@container console-page (max-width: 440px) {
		.am-table th,
		.am-table td {
			padding-inline: 12px;
		}

		.am-foot,
		.am-test {
			flex-direction: column;
			align-items: stretch;
		}

		.am-foot :global(.am-save) {
			margin-inline-start: 0;
		}

		.am-foot :global(.am-save),
		.am-test :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
		}
	}
</style>
