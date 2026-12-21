<script lang="ts">
	import type { Component } from 'svelte';
	import { Check, Copy, Database, Download, FolderOpen, KeyRound, Lock, Play, RefreshCw, Shield, SquareTerminal, Table2, Zap, type LucideProps } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { QueryResult, RelayReady, RelayRule, RelaySetup } from '$lib/adapters/api';
	import type { DatabaseView, RelayView } from '$lib/server/workspace';
	import { cellText } from '$lib/projects/database';
	import Button from '$lib/ds/actions/Button.svelte';
	import IconButton from '$lib/ds/actions/IconButton.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Segmented from '$lib/ds/inputs/Segmented.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import TableChip from '$lib/ds/projects/TableChip.svelte';
	import RowsGrid from '$lib/ds/projects/RowsGrid.svelte';
	import SectionLabel from '$lib/ds/status/SectionLabel.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import type { DatabaseSection } from './workspace.svelte';

	type Props = {
		projectId: string;
		source: 'development' | 'production';
		published: boolean;
		canRead: boolean;
		section: DatabaseSection;
		database: DatabaseView | null;
		dbLoading: boolean;
		relay: RelayView | null;
		relayLoading: boolean;
		relayRetrying: boolean;
		dbAutoconfiguring?: boolean;
		editingRows: boolean;
		browsed: { table: { schema: string; name: string }; rows: QueryResult } | null;
		dbKey: string[] | null;
		querySql: string;
		queryRunning: boolean;
		queryResult: QueryResult | null;
		queryError: string | null;
		compact?: boolean;
		onSourceChange: (source: 'development' | 'production') => void;
		onSectionChange: (section: DatabaseSection) => void;
		onTableSelect: (schemaTable: string) => void;
		onToggleEdit: () => void;
		onSaveCell: (row: number, column: number, value: string) => Promise<boolean>;
		onRefresh: () => void;
		onRetryRelay: () => void;
		onAutoconfigDevDb?: () => void;
		onQuerySqlChange: (sql: string) => void;
		onRunQuery: (overrideSql?: string) => void;
		onOpenTableInQuery: (tableName: string) => void;
		onOpenSecrets: () => void;
	};

	let {
		projectId,
		source,
		published,
		canRead,
		section,
		database,
		dbLoading,
		relay,
		relayLoading,
		relayRetrying,
		dbAutoconfiguring = false,
		editingRows,
		browsed,
		dbKey,
		querySql,
		queryRunning,
		queryResult,
		queryError,
		compact = false,
		onSourceChange,
		onSectionChange,
		onTableSelect,
		onToggleEdit,
		onSaveCell,
		onRefresh,
		onRetryRelay,
		onAutoconfigDevDb,
		onQuerySqlChange,
		onRunQuery,
		onOpenTableInQuery,
		onOpenSecrets,
	}: Props = $props();

	let tableView = $state<'data' | 'schema'>('data');
	let copiedField = $state<string | null>(null);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	const relayReady = $derived<RelayReady | null>(
		relay && !('error' in relay) && relay.backend === 'relay' && !('setup' in relay) ? relay : null,
	);
	const relaySetup = $derived<RelaySetup | null>(
		relay && !('error' in relay) && relay.backend === 'relay' && 'setup' in relay ? relay.setup : null,
	);
	const tablesList = $derived(database && !('error' in database) ? database.tables : []);
	const activeTable = $derived(database && !('error' in database) ? database.table : null);
	const activeRelayTable = $derived(
		relayReady && activeTable ? relayReady.tables.find((item) => item.name === activeTable.name) ?? null : null,
	);
	const activeRealtime = $derived(
		Boolean(relayReady && activeTable && relayReady.realtime.includes(activeTable.name)),
	);
	const functionEntries = $derived(
		relayReady?.functions ? Object.entries(relayReady.functions.functions) : [],
	);
	const missingSecrets = $derived(relayReady?.auth.missing_secrets ?? []);
	const authMethods = $derived(relayReady?.auth.methods ?? []);

	$effect(() => {
		if (!activeRelayTable && tableView === 'schema') tableView = 'data';
	});

	$effect(() => {
		if (!relaySetup || (relaySetup.state !== 'creating' && relaySetup.state !== 'waking')) return;
		const timer = setInterval(() => onRefresh(), 3000);
		return () => clearInterval(timer);
	});

	const rowsLabel = (count: number) =>
		count < 0 ? m.database_rows_unknown() : count === 1 ? m.database_row_one() : m.database_rows({ count });

	const ruleLabel = (rule: RelayRule) => {
		if (rule === 'anyone') return m.database_rule_anyone();
		if (rule === 'signed_in') return m.database_rule_signed_in();
		if (rule === 'owner') return m.database_rule_owner();
		return m.database_rule_service();
	};

	const navItems = $derived<
		{ id: DatabaseSection; label: string; icon: Component<LucideProps>; count?: number; warn?: boolean }[]
	>([
		{ id: 'tables', label: m.database_tab_tables(), icon: Table2, count: tablesList.length || undefined },
		{ id: 'query', label: m.database_tab_query(), icon: SquareTerminal },
		{ id: 'files', label: m.database_tab_files(), icon: FolderOpen, count: relayReady ? relayReady.buckets.length : undefined },
		{ id: 'functions', label: m.database_tab_functions(), icon: Zap, count: relayReady ? functionEntries.length : undefined },
		{
			id: 'auth',
			label: m.database_tab_auth(),
			icon: Shield,
			count: missingSecrets.length ? missingSecrets.length : relayReady ? authMethods.length : undefined,
			warn: missingSecrets.length > 0,
		},
	]);

	async function copyText(field: string, value: string) {
		try {
			await navigator.clipboard.writeText(value);
			copiedField = field;
			clearTimeout(copyTimer);
			copyTimer = setTimeout(() => {
				if (copiedField === field) copiedField = null;
			}, 1600);
		} catch {
			copiedField = null;
		}
	}

	function handleQueryKeydown(event: KeyboardEvent) {
		if ((event.metaKey || event.ctrlKey) && event.key === 'Enter') {
			event.preventDefault();
			onRunQuery();
		}
	}
</script>

<div class="flex min-h-0 flex-1 flex-col gap-3.5">
	<div class="flex flex-wrap items-center justify-between gap-2">
		<div class="flex flex-wrap items-center gap-2">
			{#if published}
				<Segmented
					label={m.database_source()}
					options={[
						{ value: 'development', label: m.database_development() },
						{ value: 'production', label: m.database_production() },
					]}
					value={source}
					onchange={(value) => onSourceChange(value as 'development' | 'production')}
				/>
			{/if}
			{#if relay && !('error' in relay)}
				<Tag kind={relay.backend === 'relay' ? 'go' : 'neutral'} label={relay.backend === 'relay' ? m.database_backend_relay() : m.database_backend_postgres()} />
			{/if}
		</div>
		{#if canRead}
			<div class="flex flex-wrap items-center gap-2">
				{#if source === 'development' && !relayReady && onAutoconfigDevDb}
					<Button variant="secondary" label={m.database_autoconfig_button()} loading={dbAutoconfiguring} onclick={onAutoconfigDevDb} />
				{/if}
				<IconButton icon={RefreshCw} label={m.database_refresh()} variant="outline" iconSize={14} disabled={dbLoading || relayLoading} onclick={onRefresh} />
			</div>
		{/if}
	</div>

	{#if relaySetup}
		{#if relaySetup.state === 'failed'}
			<div class="flex flex-col items-start gap-2">
				<Notice kind="error" text={m.database_relay_failed()} detail={relaySetup.error ?? undefined} />
				<div class="flex flex-wrap items-center gap-2">
					<Button variant="secondary" label={m.database_relay_retry()} loading={relayRetrying} onclick={onRetryRelay} />
					{#if source === 'development' && onAutoconfigDevDb}
						<Button variant="secondary" label={m.database_autoconfig_button()} loading={dbAutoconfiguring} onclick={onAutoconfigDevDb} />
					{/if}
				</div>
			</div>
		{:else}
			<Notice
				kind="info"
				text={relaySetup.state === 'creating' ? m.database_relay_creating() : m.database_relay_waking()}
				detail={relaySetup.step ?? undefined}
			/>
		{/if}
	{/if}

	{#if !canRead}
		<EmptyState icon={Database} title={m.deploy_unavailable_title()} body={m.database_unavailable_body()} />
	{:else}
		<div class={['flex min-h-0 flex-1 flex-col gap-4', !compact && 'sm:flex-row sm:gap-4']}>
			<nav
				aria-label={m.database_nav_label()}
				class={[
					'flex shrink-0 gap-1 overflow-x-auto border-b border-border pb-2.5',
					!compact && 'sm:w-44 sm:flex-col sm:overflow-visible sm:border-r sm:border-b-0 sm:pr-3 sm:pb-0',
				]}
			>
				{#each navItems as item (item.id)}
					{@const active = section === item.id}
					<button
						type="button"
						aria-current={active ? 'page' : undefined}
						onclick={() => onSectionChange(item.id)}
						class={[
							'inline-flex h-8 shrink-0 cursor-pointer items-center gap-2 rounded-sm px-2.5 text-ui whitespace-nowrap outline-offset-1 transition-colors',
							active ? 'bg-surface-2 font-medium text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text',
						]}
					>
						<span class={['inline-flex shrink-0', active ? 'text-text' : 'text-text-3']}>
							<Icon icon={item.icon} size={14} />
						</span>
						<span>{item.label}</span>
						{#if item.count !== undefined}
							<span class={['ml-auto font-mono text-label tabular-nums', item.warn ? 'text-warning' : 'text-text-3']}>
								{item.count}
							</span>
						{/if}
					</button>
				{/each}
			</nav>

			<div class="flex min-w-0 flex-1 flex-col gap-3.5">
				{#if section === 'tables'}
					{#if !database && dbLoading}
						<p role="status" class="text-ui text-text-3">{m.database_loading()}</p>
					{:else if database && 'error' in database}
						<EmptyState
							icon={Database}
							title={database.status === 404 ? m.database_none_title() : m.database_failed_title()}
							body={database.error || m.database_failed_body()}
						/>
					{:else if database && !database.tables.length}
						<EmptyState icon={Database} title={m.database_empty_title()} body={m.database_empty_body()} />
					{:else if database}
						<div class="flex flex-wrap gap-2">
							{#each database.tables as table (`${table.schema}.${table.name}`)}
								<TableChip
									name={table.name}
									rows={rowsLabel(table.rows_estimate)}
									selected={database.table?.name === table.name && database.table?.schema === table.schema}
									onclick={() => onTableSelect(`${table.schema}.${table.name}`)}
								/>
							{/each}
						</div>

						{#if database.table}
							<div class="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-2.5">
								<div class="flex flex-wrap items-center gap-2">
									<span class="font-mono text-ui font-medium text-text">{database.table.name}</span>
									{#if activeRelayTable}
										<Tag kind={activeRelayTable.rls_enabled ? 'go' : 'no-go'} label={activeRelayTable.rls_enabled ? m.database_rls_on() : m.database_rls_off()} />
										{#if activeRealtime}
											<Tag kind="go" label={m.database_realtime()} />
										{/if}
									{/if}
								</div>
								<div class="flex flex-wrap items-center gap-2">
									{#if activeRelayTable}
										<Segmented
											label={m.database_view_mode()}
											options={[
												{ value: 'data', label: m.database_view_data() },
												{ value: 'schema', label: m.database_view_schema() },
											]}
											value={tableView}
											onchange={(value) => (tableView = value as 'data' | 'schema')}
										/>
									{/if}
									<Button variant="ghost" iconStart={SquareTerminal} label={m.database_open_in_sql()} onclick={() => onOpenTableInQuery(database.table!.name)} />
								</div>
							</div>
						{/if}

						{#if tableView === 'schema' && activeRelayTable}
							<div class="flex flex-col gap-3">
								<SectionLabel label={m.database_columns_heading()} count={activeRelayTable.columns.length} />
								<div class="overflow-x-auto rounded-sm outline -outline-offset-1 outline-border">
									<table aria-label={m.database_columns_heading()} class="w-full border-collapse font-mono text-label">
										<thead>
											<tr class="h-8 bg-surface-2 text-text-3">
												<th scope="col" class="px-3 text-left font-normal tracking-label whitespace-nowrap uppercase">{m.database_column_name()}</th>
												<th scope="col" class="px-3 text-left font-normal tracking-label whitespace-nowrap uppercase">{m.database_column_type()}</th>
												<th scope="col" class="px-3 text-left font-normal tracking-label whitespace-nowrap uppercase">{m.database_column_nullable()}</th>
											</tr>
										</thead>
										<tbody>
											{#each activeRelayTable.columns as col (col.name)}
												<tr class="h-8 border-t border-border text-text">
													<td class="px-3 whitespace-nowrap">{col.name}</td>
													<td class="px-3 whitespace-nowrap text-text-2">{col.type}</td>
													<td class="px-3 whitespace-nowrap text-text-3">{col.nullable ? m.database_nullable_yes() : m.database_nullable_no()}</td>
												</tr>
											{/each}
										</tbody>
									</table>
								</div>

								<SectionLabel label={m.database_policies_heading()} count={activeRelayTable.policies.length} />
								{#if activeRelayTable.policies.length === 0}
									<p class="rounded-sm bg-surface-2 px-3 py-2.5 text-ui text-text-2">{m.database_policies_empty()}</p>
								{:else}
									<div class="flex flex-col gap-2">
										{#each activeRelayTable.policies as policy (policy.name)}
											<div class="flex flex-col gap-1.5 rounded-sm border border-border bg-bg p-3">
												<div class="flex flex-wrap items-center justify-between gap-2">
													<span class="font-mono text-ui font-medium text-text">{policy.name}</span>
													<Tag kind="neutral" label={policy.command} />
												</div>
												{#if policy.using}
													<p class="font-mono text-label break-all text-text-2">
														<span class="text-text-3">{m.database_policy_using()}:</span> {policy.using}
													</p>
												{/if}
												{#if policy.check}
													<p class="font-mono text-label break-all text-text-2">
														<span class="text-text-3">{m.database_policy_check()}:</span> {policy.check}
													</p>
												{/if}
											</div>
										{/each}
									</div>
								{/if}
							</div>
						{:else}
							{#if database.rows && database.table}
								{@const columns = database.rows.columns}
								{@const raw = database.rows.rows}
								<RowsGrid
									label={database.table.name}
									{columns}
									rows={raw.map((row) => row.map(cellText))}
									edit={!compact && editingRows && dbKey
										? {
												locked: dbKey.map((name) => columns.indexOf(name)),
												initial: (row, column) =>
													raw[row][column] === null || raw[row][column] === undefined
														? ''
														: typeof raw[row][column] === 'object'
															? JSON.stringify(raw[row][column])
															: String(raw[row][column]),
												onsave: onSaveCell,
												cellLabel: (row, column) => m.database_edit_cell({ column: columns[column], row: row + 1 }),
											}
										: undefined}
								/>
								<p class="font-mono text-label text-text-3">
									{database.rows.truncated ? m.database_showing_first({ count: database.rows.rows.length }) : rowsLabel(database.rows.rows.length)}
								</p>
							{/if}

							{#if !compact}
								<p class="flex items-center gap-2.5 rounded-sm bg-surface-2 px-3 py-2.5 text-ui text-text-2">
									<span class="inline-flex shrink-0"><Icon icon={Lock} size={14} /></span>
									{editingRows && browsed
										? m.database_editing_note({ table: browsed.table.name, database: source === 'production' ? m.database_production() : m.database_development() })
										: browsed && !dbKey
											? m.database_no_key()
											: m.database_read_only_edit()}
								</p>
								<div class="flex flex-wrap gap-2">
									<Button variant="secondary" label={editingRows ? m.database_done_editing() : m.database_edit_rows()} disabled={!dbKey} onclick={onToggleEdit} />
									<Button variant="secondary" iconStart={Download} label={m.database_download_dump()} href={`/projects/${projectId}/database/dump?source=${source}`} />
								</div>
							{/if}
						{/if}
					{/if}
				{:else if section === 'query'}
					{#if tablesList.length > 0}
						<div class="flex flex-col gap-1.5">
							<SectionLabel label={m.database_query_quick_tables()} />
							<div class="flex flex-wrap gap-1.5">
								{#each tablesList as table (`${table.schema}.${table.name}`)}
									<button
										type="button"
										onclick={() => onOpenTableInQuery(table.name)}
										class="inline-flex h-7 cursor-pointer items-center rounded-sm border border-border px-2 font-mono text-label text-text-2 transition-colors hover:bg-surface-2 hover:text-text"
									>
										{table.name}
									</button>
								{/each}
							</div>
						</div>
					{/if}

					<div class="flex flex-col gap-2">
						<textarea
							aria-label={m.database_query_label()}
							placeholder={m.database_query_placeholder()}
							value={querySql}
							oninput={(event) => onQuerySqlChange((event.currentTarget as HTMLTextAreaElement).value)}
							onkeydown={handleQueryKeydown}
							rows={compact ? 4 : 6}
							spellcheck="false"
							class="min-h-24 w-full resize-y rounded-sm border border-border-strong bg-bg p-3 font-mono text-label text-text outline-none focus:border-focus"
						></textarea>
						<div class="flex flex-wrap items-center justify-between gap-2">
							<div class="flex flex-wrap items-center gap-2.5">
								<Button
									variant="primary"
									iconStart={Play}
									label={queryRunning ? m.database_query_running() : m.database_query_run()}
									loading={queryRunning}
									disabled={!querySql.trim()}
									onclick={() => onRunQuery()}
								/>
								<span class="font-mono text-label text-text-3">{m.database_query_shortcut()}</span>
							</div>
							{#if queryResult}
								<div class="flex flex-wrap items-center gap-2 font-mono text-label text-text-3 tabular-nums">
									<span>{m.database_query_took({ ms: queryResult.took_ms })}</span>
									{#if queryResult.rows_affected !== null}
										<span>· {m.database_query_affected({ count: queryResult.rows_affected })}</span>
									{/if}
								</div>
							{/if}
						</div>
					</div>

					{#if queryError}
						<Notice kind="error" text={m.database_query_failed()} detail={queryError} />
					{/if}

					{#if queryResult}
						{#if queryResult.columns.length > 0}
							<RowsGrid
								label={m.database_tab_query()}
								columns={queryResult.columns}
								rows={queryResult.rows.map((row) => row.map(cellText))}
							/>
							<p class="font-mono text-label text-text-3">
								{queryResult.truncated ? m.database_showing_first({ count: queryResult.rows.length }) : rowsLabel(queryResult.rows.length)}
							</p>
						{:else}
							<p class="rounded-sm bg-surface-2 px-3 py-2.5 text-ui text-text-2">{m.database_query_empty_rows()}</p>
						{/if}
					{/if}
				{:else if section === 'files'}
					{#if !relay && relayLoading}
						<p role="status" class="text-ui text-text-3">{m.database_loading()}</p>
					{:else if !relayReady}
						<EmptyState icon={FolderOpen} title={m.database_files_empty_title()} body={m.database_files_drizzle_body()} />
					{:else if !relayReady.buckets.length}
						<EmptyState icon={FolderOpen} title={m.database_files_empty_title()} body={m.database_files_empty_body()} />
					{:else}
						<SectionLabel label={m.database_files_heading()} count={relayReady.buckets.length} />
						<div class="flex flex-col gap-2">
							{#each relayReady.buckets as bucket (bucket.name)}
								<div class="flex flex-col gap-2 rounded-sm border border-border bg-bg p-3">
									<div class="flex flex-wrap items-center justify-between gap-2">
										<span class="font-mono text-ui font-medium text-text">{bucket.name}</span>
										<Tag kind={bucket.public ? 'go' : 'neutral'} label={bucket.public ? m.database_bucket_public() : m.database_bucket_private()} />
									</div>
									<div class="flex flex-wrap items-center gap-3 font-mono text-label text-text-2">
										<span>{m.database_bucket_read({ rule: ruleLabel(bucket.read) })}</span>
										<span>{m.database_bucket_write({ rule: ruleLabel(bucket.write) })}</span>
										<span>{m.database_bucket_max_size({ mb: bucket.max_size_mb })}</span>
									</div>
									{#if bucket.types.length > 0}
										<div class="flex flex-wrap gap-1.5">
											{#each bucket.types as mime (mime)}
												<span class="rounded-xs border border-border bg-surface-2 px-1.5 py-0.5 font-mono text-label text-text-2">{mime}</span>
											{/each}
										</div>
									{/if}
								</div>
							{/each}
						</div>
					{/if}
				{:else if section === 'functions'}
					{#if !relay && relayLoading}
						<p role="status" class="text-ui text-text-3">{m.database_loading()}</p>
					{:else if !relayReady}
						<EmptyState icon={Zap} title={m.database_functions_empty_title()} body={m.database_functions_drizzle_body()} />
					{:else if !relayReady.functions || !functionEntries.length}
						<EmptyState icon={Zap} title={m.database_functions_empty_title()} body={m.database_functions_empty_body()} />
					{:else}
						<div class="flex flex-wrap items-center justify-between gap-2">
							<SectionLabel label={m.database_functions_heading()} count={functionEntries.length} />
							<Tag kind="neutral" label={m.database_functions_version({ version: relayReady.functions.version })} />
						</div>
						<div class="flex flex-col gap-2">
							{#each functionEntries as [name, cfg] (name)}
								<div class="flex flex-col gap-1.5 rounded-sm border border-border bg-bg p-3">
									<div class="flex flex-wrap items-center justify-between gap-2">
										<span class="font-mono text-ui font-medium text-text">{name}</span>
										<Tag kind={cfg.auth === 'public' ? 'go' : 'neutral'} label={cfg.auth === 'public' ? m.database_function_public() : m.database_function_auth()} />
									</div>
									<p class="font-mono text-label break-all text-text-3">/functions/{name}</p>
									<div class="flex flex-wrap items-center gap-3 font-mono text-label text-text-2">
										<span>{m.database_function_timeout({ seconds: cfg.timeout })}</span>
										{#if cfg.schedule}
											<span>{m.database_function_schedule({ schedule: cfg.schedule })}</span>
										{/if}
									</div>
								</div>
							{/each}
						</div>
					{/if}
				{:else if section === 'auth'}
					{#if !relay && relayLoading}
						<p role="status" class="text-ui text-text-3">{m.database_loading()}</p>
					{:else if !relayReady}
						<EmptyState icon={Shield} title={m.database_auth_empty_title()} body={m.database_auth_drizzle_body()} />
					{:else}
						{#if missingSecrets.length > 0}
							<div class="flex flex-col items-start gap-2">
								<Notice kind="warning" text={m.database_auth_missing_secrets({ names: missingSecrets.join(', ') })} />
								<Button variant="secondary" iconStart={KeyRound} label={m.database_auth_open_secrets()} onclick={onOpenSecrets} />
							</div>
						{/if}

						<div class="flex flex-col gap-2">
							<SectionLabel label={m.database_auth_methods()} count={authMethods.length} />
							{#if authMethods.length === 0}
								<EmptyState icon={Shield} title={m.database_auth_empty_title()} body={m.database_auth_empty_body()} />
							{:else}
								<div class="flex flex-wrap gap-1.5">
									{#each authMethods as method (method)}
										<Tag kind="go" label={method} />
									{/each}
								</div>
							{/if}
						</div>

						{#if relayReady.auth.oidc?.length}
							<div class="flex flex-col gap-2">
								<SectionLabel label={m.database_auth_oidc()} count={relayReady.auth.oidc.length} />
								<div class="flex flex-col gap-2">
									{#each relayReady.auth.oidc as provider (provider.id)}
										<div class="flex flex-col gap-1 rounded-sm border border-border bg-bg p-3">
											<span class="font-mono text-ui font-medium text-text">{provider.id}</span>
											<span class="font-mono text-label break-all text-text-2">{provider.issuer}</span>
											<span class="font-mono text-label break-all text-text-3">{provider.client_id}</span>
										</div>
									{/each}
								</div>
							</div>
						{/if}

						{#if relayReady.auth.session_ttl_days || relayReady.auth.smtp}
							<div class="flex flex-wrap gap-3 font-mono text-label text-text-2">
								{#if relayReady.auth.session_ttl_days}
									<span>{m.database_auth_session_ttl({ days: relayReady.auth.session_ttl_days })}</span>
								{/if}
								{#if relayReady.auth.smtp}
									<span>{m.database_auth_smtp({ host: relayReady.auth.smtp.host, port: relayReady.auth.smtp.port })}</span>
								{/if}
							</div>
						{/if}

						{#if relayReady.auth.redirect_urls?.length}
							<div class="flex flex-col gap-1.5">
								<SectionLabel label={m.database_auth_redirects()} count={relayReady.auth.redirect_urls.length} />
								<div class="flex flex-col gap-1 rounded-sm border border-border bg-bg p-2.5">
									{#each relayReady.auth.redirect_urls as redirectUrl (redirectUrl)}
										<span class="font-mono text-label break-all text-text-2">{redirectUrl}</span>
									{/each}
								</div>
							</div>
						{/if}

						<div class="flex flex-col gap-2 border-t border-border pt-3">
							<SectionLabel label={m.database_connection_heading()} />
							<div class="flex flex-col gap-2 rounded-sm border border-border bg-bg p-3">
								<div class="flex items-center justify-between gap-2">
									<div class="min-w-0 flex-1">
										<p class="font-mono text-label text-text-3">{m.database_connection_url()}</p>
										<p class="truncate font-mono text-label text-text">{relayReady.url}</p>
									</div>
									<IconButton
										icon={copiedField === 'url' ? Check : Copy}
										label={copiedField === 'url' ? m.database_copied() : m.database_copy()}
										variant="ghost"
										iconSize={14}
										onclick={() => void copyText('url', relayReady.url)}
									/>
								</div>
								<div class="flex items-center justify-between gap-2 border-t border-border pt-2">
									<div class="min-w-0 flex-1">
										<p class="font-mono text-label text-text-3">{m.database_connection_anon_key()}</p>
										<p class="truncate font-mono text-label text-text">{relayReady.anon_key}</p>
									</div>
									<IconButton
										icon={copiedField === 'key' ? Check : Copy}
										label={copiedField === 'key' ? m.database_copied() : m.database_copy()}
										variant="ghost"
										iconSize={14}
										onclick={() => void copyText('key', relayReady.anon_key)}
									/>
								</div>
							</div>
						</div>
					{/if}
				{/if}
			</div>
		</div>
	{/if}
</div>
