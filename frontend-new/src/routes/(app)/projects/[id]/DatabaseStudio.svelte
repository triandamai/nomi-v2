<script lang="ts">
	import { tick, type Component } from 'svelte';
	import {
		AlertTriangle,
		Check,
		Copy,
		Database,
		Download,
		FolderOpen,
		KeyRound,
		Lock,
		Play,
		RefreshCw,
		Shield,
		SquareTerminal,
		Table2,
		Zap,
		type LucideProps,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { QueryResult, RelayReady, RelayRule, RelaySetup } from '$lib/adapters/api';
	import type { DatabaseView, RelayView } from '$lib/server/workspace';
	import { cellText } from '$lib/projects/database';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import { sanitizeUiError } from './panels/plainError';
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
		onQuerySqlChange: (sql: string) => void;
		onRunQuery: (overrideSql?: string) => void;
		onOpenTableInQuery: (tableName: string) => void;
		onOpenSecrets: () => void;
		class?: string;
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
		onQuerySqlChange,
		onRunQuery,
		onOpenTableInQuery,
		onOpenSecrets,
		class: className = '',
	}: Props = $props();

	let tableView = $state<'data' | 'schema'>('data');
	let copiedField = $state<string | null>(null);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	let editCell = $state<{ row: number; column: number } | null>(null);
	let editDraft = $state('');
	let cellSaving = $state(false);
	let cellInput = $state<HTMLInputElement | null>(null);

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

	const lockedCols = $derived.by(() => {
		if (!database || 'error' in database || !database.rows || !dbKey) return [] as number[];
		return dbKey.map((name) => database.rows!.columns.indexOf(name));
	});

	$effect(() => {
		if (!activeRelayTable && tableView === 'schema') tableView = 'data';
	});

	$effect(() => {
		if (!editingRows) editCell = null;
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

	function initialCellValue(raw: unknown[][], rowIdx: number, colIdx: number): string {
		const val = raw[rowIdx]?.[colIdx];
		if (val === null || val === undefined) return '';
		return typeof val === 'object' ? JSON.stringify(val) : String(val);
	}

	async function startCellEdit(raw: unknown[][], rowIdx: number, colIdx: number) {
		if (compact || !editingRows || !dbKey) return;
		editCell = { row: rowIdx, column: colIdx };
		editDraft = initialCellValue(raw, rowIdx, colIdx);
		await tick();
		cellInput?.select();
	}

	async function commitCellEdit() {
		if (!editCell || cellSaving) return;
		cellSaving = true;
		const ok = await onSaveCell(editCell.row, editCell.column, editDraft);
		cellSaving = false;
		if (ok) editCell = null;
	}

	function handleCellKeydown(event: KeyboardEvent) {
		if (event.key === 'Enter') {
			event.preventDefault();
			void commitCellEdit();
		} else if (event.key === 'Escape') {
			event.preventDefault();
			event.stopPropagation();
			editCell = null;
		}
	}

	function keyboardScroll(node: HTMLElement) {
		node.tabIndex = 0;
	}
</script>

<div class={`ds-root ${className}`.trim()} data-nv-database-studio="" data-compact={compact ? 'true' : undefined}>
	<div class="ds-top">
		<div class="ds-top-lead">
			{#if published}
				<Segmented
					ariaLabel={m.database_source()}
					size="sm"
					options={[
						{ value: 'development', label: m.database_development() },
						{ value: 'production', label: m.database_production() },
					]}
					value={source}
					onchange={(value) => onSourceChange(value as 'development' | 'production')}
				/>
			{/if}
			{#if relay && !('error' in relay)}
				<Badge tone={relay.backend === 'relay' ? 'accent' : 'neutral'} dot={relay.backend === 'relay'}>
					{relay.backend === 'relay' ? m.database_backend_relay() : m.database_backend_postgres()}
				</Badge>
			{/if}
		</div>
		{#if canRead}
			<Button
				variant="secondary"
				size="sm"
				iconOnly
				ariaLabel={m.database_refresh()}
				disabled={dbLoading || relayLoading}
				onclick={onRefresh}
			>
				<Icon icon={RefreshCw} size={14} />
			</Button>
		{/if}
	</div>

	{#if relaySetup}
		{#if relaySetup.state === 'failed'}
			<StateBanner
				kind="error"
				title={m.database_relay_failed()}
				detail={sanitizeUiError(relaySetup.error, m.database_failed_body())}
				actionLabel={m.database_relay_retry()}
				onAction={onRetryRelay}
			/>
		{:else}
			<div class="ds-status-card" role="status">
				<span class="ds-status-dot" aria-hidden="true"></span>
				<div class="ds-status-copy">
					<span class="ds-status-title">
						{relaySetup.state === 'creating' ? m.database_relay_creating() : m.database_relay_waking()}
					</span>
					{#if relaySetup.step}
						<span class="ds-status-detail">{relaySetup.step}</span>
					{/if}
				</div>
			</div>
		{/if}
	{/if}

	{#if !canRead}
		<StateBanner
			kind="empty"
			title={m.deploy_unavailable_title()}
			detail={m.database_unavailable_body()}
		/>
	{:else}
		<div class="ds-layout" data-compact={compact ? 'true' : undefined}>
			<nav class="ds-nav" aria-label={m.database_nav_label()} data-nv-scroll>
				{#each navItems as item (item.id)}
					{@const active = section === item.id}
					<button
						type="button"
						class="ds-nav-btn"
						data-active={active ? 'true' : undefined}
						aria-current={active ? 'page' : undefined}
						onclick={() => onSectionChange(item.id)}
					>
						<span class="ds-nav-icon" aria-hidden="true">
							<Icon icon={item.icon} size={14} />
						</span>
						<span class="ds-nav-label">{item.label}</span>
						{#if item.count !== undefined}
							<span class="ds-nav-count" data-warn={item.warn ? 'true' : undefined}>{item.count}</span>
						{/if}
					</button>
				{/each}
			</nav>

			<div class="ds-stage">
				{#if section === 'tables'}
					{#if !database && dbLoading}
						<div class="ds-loading" role="status" aria-label={m.database_loading()}>
							<Skeleton shape="line" width="42%" height="14px" />
							<Skeleton shape="card" height="148px" />
						</div>
					{:else if database && 'error' in database}
						{#if database.status === 404}
							<StateBanner
								kind="empty"
								title={m.database_none_title()}
								detail={m.database_empty_body()}
							/>
						{:else}
							<StateBanner
								kind="error"
								title={m.database_failed_title()}
								detail={sanitizeUiError(database.error, m.database_failed_body())}
								actionLabel={m.database_relay_retry()}
								onAction={onRefresh}
							/>
						{/if}
					{:else if database && !database.tables.length}
						<StateBanner
							kind="empty"
							title={m.database_empty_title()}
							detail={m.database_empty_body()}
						/>
					{:else if database}
						<div class="ds-chip-row" data-nv-scroll>
							{#each database.tables as table (`${table.schema}.${table.name}`)}
								{@const selected = database.table?.name === table.name && database.table?.schema === table.schema}
								<button
									type="button"
									class="ds-table-chip"
									data-selected={selected ? 'true' : undefined}
									aria-pressed={selected}
									onclick={() => onTableSelect(`${table.schema}.${table.name}`)}
								>
									<span class="ds-table-chip-name">{table.name}</span>
									<span class="ds-table-chip-rows">{rowsLabel(table.rows_estimate)}</span>
								</button>
							{/each}
						</div>

						{#if database.table}
							<div class="ds-table-bar">
								<div class="ds-table-meta">
									<span class="ds-mono-title">{database.table.name}</span>
									{#if activeRelayTable}
										<Badge tone={activeRelayTable.rls_enabled ? 'accent' : 'danger'}>
											{activeRelayTable.rls_enabled ? m.database_rls_on() : m.database_rls_off()}
										</Badge>
										{#if activeRealtime}
											<Badge tone="accent" dot>{m.database_realtime()}</Badge>
										{/if}
									{/if}
								</div>
								<div class="ds-table-controls">
									{#if activeRelayTable}
										<Segmented
											ariaLabel={m.database_view_mode()}
											size="sm"
											options={[
												{ value: 'data', label: m.database_view_data() },
												{ value: 'schema', label: m.database_view_schema() },
											]}
											value={tableView}
											onchange={(value) => (tableView = value as 'data' | 'schema')}
										/>
									{/if}
									<Button
										variant="ghost"
										size="sm"
										onclick={() => onOpenTableInQuery(database.table!.name)}
									>
										<Icon icon={SquareTerminal} size={13} />
										<span>{m.database_open_in_sql()}</span>
									</Button>
								</div>
							</div>
						{/if}

						{#if tableView === 'schema' && activeRelayTable}
							<div class="ds-stack">
								<div class="ds-sec-head">
									<h3 class="ds-sec-title">{m.database_columns_heading()}</h3>
									<Badge tone="neutral">{activeRelayTable.columns.length}</Badge>
								</div>
								<div
									class="ds-table-wrap"
									data-nv-scroll=""
									role="region"
									aria-label={m.database_columns_heading()}
									use:keyboardScroll
								>
									<table class="ds-table">
										<thead>
											<tr>
												<th scope="col">{m.database_column_name()}</th>
												<th scope="col">{m.database_column_type()}</th>
												<th scope="col">{m.database_column_nullable()}</th>
											</tr>
										</thead>
										<tbody>
											{#each activeRelayTable.columns as col (col.name)}
												<tr>
													<td class="ds-cell-strong">{col.name}</td>
													<td class="ds-cell-muted">{col.type}</td>
													<td class="ds-cell-subtle">
														{col.nullable ? m.database_nullable_yes() : m.database_nullable_no()}
													</td>
												</tr>
											{/each}
										</tbody>
									</table>
								</div>

								<div class="ds-sec-head">
									<h3 class="ds-sec-title">{m.database_policies_heading()}</h3>
									<Badge tone="neutral">{activeRelayTable.policies.length}</Badge>
								</div>
								{#if activeRelayTable.policies.length === 0}
									<p class="ds-note-box">{m.database_policies_empty()}</p>
								{:else}
									<div class="ds-card-list">
										{#each activeRelayTable.policies as policy (policy.name)}
											<div class="ds-item-card">
												<div class="ds-item-head">
													<span class="ds-mono-title">{policy.name}</span>
													<Badge tone="neutral">{policy.command}</Badge>
												</div>
												{#if policy.using}
													<p class="ds-code-line">
														<span class="ds-code-key">{m.database_policy_using()}:</span>
														{policy.using}
													</p>
												{/if}
												{#if policy.check}
													<p class="ds-code-line">
														<span class="ds-code-key">{m.database_policy_check()}:</span>
														{policy.check}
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
								{@const canEdit = !compact && editingRows && Boolean(dbKey)}
								<div
									class="ds-table-wrap"
									data-nv-scroll=""
									role="region"
									aria-label={database.table.name}
									use:keyboardScroll
								>
									<table class="ds-table" aria-label={database.table.name}>
										<thead>
											<tr>
												{#each columns as column (column)}
													<th scope="col">{column}</th>
												{/each}
											</tr>
										</thead>
										<tbody>
											{#each raw as row, rIdx (rIdx)}
												<tr>
													{#each row as rawCell, cIdx (cIdx)}
														{@const formatted = cellText(rawCell)}
														{#if canEdit && !lockedCols.includes(cIdx)}
															<td class="ds-cell-editable">
																{#if editCell?.row === rIdx && editCell.column === cIdx}
																	<input
																		bind:this={cellInput}
																		bind:value={editDraft}
																		aria-label={m.database_edit_cell({ column: columns[cIdx], row: rIdx + 1 })}
																		disabled={cellSaving}
																		onkeydown={handleCellKeydown}
																		class="ds-cell-input"
																	/>
																{:else}
																	<button
																		type="button"
																		aria-label={m.database_edit_cell({ column: columns[cIdx], row: rIdx + 1 })}
																		onclick={() => void startCellEdit(raw, rIdx, cIdx)}
																		class="ds-cell-btn"
																	>
																		{formatted}
																	</button>
																{/if}
															</td>
														{:else}
															<td>{formatted}</td>
														{/if}
													{/each}
												</tr>
											{/each}
										</tbody>
									</table>
								</div>
								<p class="ds-meta-line">
									{database.rows.truncated
										? m.database_showing_first({ count: database.rows.rows.length })
										: rowsLabel(database.rows.rows.length)}
								</p>
							{/if}

							{#if !compact}
								<p class="ds-note-box">
									<span class="ds-note-icon" aria-hidden="true"><Icon icon={Lock} size={14} /></span>
									<span>
										{editingRows && browsed
											? m.database_editing_note({
													table: browsed.table.name,
													database: source === 'production' ? m.database_production() : m.database_development(),
												})
											: browsed && !dbKey
												? m.database_no_key()
												: m.database_read_only_edit()}
									</span>
								</p>
								<div class="ds-actions" data-count="2">
									<Button variant="secondary" size="sm" disabled={!dbKey} onclick={onToggleEdit}>
										<span>{editingRows ? m.database_done_editing() : m.database_edit_rows()}</span>
									</Button>
									<Button
										variant="secondary"
										size="sm"
										href={`/projects/${projectId}/database/dump?source=${source}`}
									>
										<Icon icon={Download} size={13} />
										<span>{m.database_download_dump()}</span>
									</Button>
								</div>
							{/if}
						{/if}
					{/if}
				{:else if section === 'query'}
					{#if tablesList.length > 0}
						<div class="ds-stack-sm">
							<h3 class="ds-sec-title">{m.database_query_quick_tables()}</h3>
							<div class="ds-quick-row">
								{#each tablesList as table (`${table.schema}.${table.name}`)}
									<button
										type="button"
										class="ds-quick-chip"
										onclick={() => onOpenTableInQuery(table.name)}
									>
										{table.name}
									</button>
								{/each}
							</div>
						</div>
					{/if}

					<div class="ds-sql-card">
						<textarea
							aria-label={m.database_query_label()}
							placeholder={m.database_query_placeholder()}
							value={querySql}
							oninput={(event) => onQuerySqlChange(event.currentTarget.value)}
							onkeydown={handleQueryKeydown}
							rows={compact ? 4 : 6}
							spellcheck="false"
							class="ds-sql-input"
						></textarea>
						<div class="ds-sql-foot">
							<div class="ds-sql-meta">
								<span class="ds-meta-line">{m.database_query_shortcut()}</span>
								{#if queryResult}
									<span class="ds-meta-line">
										{m.database_query_took({ ms: queryResult.took_ms })}
										{#if queryResult.rows_affected !== null}
											· {m.database_query_affected({ count: queryResult.rows_affected })}
										{/if}
									</span>
								{/if}
							</div>
							<div class="ds-sql-cta">
								<Button
									variant="primary"
									size="sm"
									loading={queryRunning}
									disabled={!querySql.trim()}
									onclick={() => onRunQuery()}
								>
									<Icon icon={Play} size={13} />
									<span>{queryRunning ? m.database_query_running() : m.database_query_run()}</span>
								</Button>
							</div>
						</div>
					</div>

					{#if queryError}
						<StateBanner
							kind="error"
							title={m.database_query_failed()}
							detail={sanitizeUiError(queryError, m.database_failed_body())}
						/>
					{/if}

					{#if queryResult}
						{#if queryResult.columns.length > 0}
							<div
								class="ds-table-wrap"
								data-nv-scroll=""
								role="region"
								aria-label={m.database_tab_query()}
								use:keyboardScroll
							>
								<table class="ds-table" aria-label={m.database_tab_query()}>
									<thead>
										<tr>
											{#each queryResult.columns as column (column)}
												<th scope="col">{column}</th>
											{/each}
										</tr>
									</thead>
									<tbody>
										{#each queryResult.rows as row, rIdx (rIdx)}
											<tr>
												{#each row as cell, cIdx (cIdx)}
													<td>{cellText(cell)}</td>
												{/each}
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
							<p class="ds-meta-line">
								{queryResult.truncated
									? m.database_showing_first({ count: queryResult.rows.length })
									: rowsLabel(queryResult.rows.length)}
							</p>
						{:else}
							<p class="ds-note-box">{m.database_query_empty_rows()}</p>
						{/if}
					{/if}
				{:else if section === 'files'}
					{#if !relay && relayLoading}
						<div class="ds-loading" role="status" aria-label={m.database_loading()}>
							<Skeleton shape="line" width="38%" height="14px" />
							<Skeleton shape="card" height="96px" />
						</div>
					{:else if !relayReady}
						<StateBanner
							kind="empty"
							title={m.database_files_empty_title()}
							detail={m.database_files_drizzle_body()}
						/>
					{:else if !relayReady.buckets.length}
						<StateBanner
							kind="empty"
							title={m.database_files_empty_title()}
							detail={m.database_files_empty_body()}
						/>
					{:else}
						<div class="ds-sec-head">
							<h3 class="ds-sec-title">{m.database_files_heading()}</h3>
							<Badge tone="neutral">{relayReady.buckets.length}</Badge>
						</div>
						<div class="ds-card-list">
							{#each relayReady.buckets as bucket (bucket.name)}
								<div class="ds-item-card">
									<div class="ds-item-head">
										<span class="ds-mono-title">{bucket.name}</span>
										<Badge tone={bucket.public ? 'accent' : 'neutral'}>
											{bucket.public ? m.database_bucket_public() : m.database_bucket_private()}
										</Badge>
									</div>
									<div class="ds-meta-row">
										<span>{m.database_bucket_read({ rule: ruleLabel(bucket.read) })}</span>
										<span>{m.database_bucket_write({ rule: ruleLabel(bucket.write) })}</span>
										<span>{m.database_bucket_max_size({ mb: bucket.max_size_mb })}</span>
									</div>
									{#if bucket.types.length > 0}
										<div class="ds-tag-row">
											{#each bucket.types as mime (mime)}
												<span class="ds-mime-pill">{mime}</span>
											{/each}
										</div>
									{/if}
								</div>
							{/each}
						</div>
					{/if}
				{:else if section === 'functions'}
					{#if !relay && relayLoading}
						<div class="ds-loading" role="status" aria-label={m.database_loading()}>
							<Skeleton shape="line" width="38%" height="14px" />
							<Skeleton shape="card" height="96px" />
						</div>
					{:else if !relayReady}
						<StateBanner
							kind="empty"
							title={m.database_functions_empty_title()}
							detail={m.database_functions_drizzle_body()}
						/>
					{:else if !relayReady.functions || !functionEntries.length}
						<StateBanner
							kind="empty"
							title={m.database_functions_empty_title()}
							detail={m.database_functions_empty_body()}
						/>
					{:else}
						<div class="ds-sec-head">
							<div class="ds-sec-head-left">
								<h3 class="ds-sec-title">{m.database_functions_heading()}</h3>
								<Badge tone="neutral">{functionEntries.length}</Badge>
							</div>
							<Badge tone="neutral">{m.database_functions_version({ version: relayReady.functions.version })}</Badge>
						</div>
						<div class="ds-card-list">
							{#each functionEntries as [name, cfg] (name)}
								<div class="ds-item-card">
									<div class="ds-item-head">
										<span class="ds-mono-title">{name}</span>
										<Badge tone={cfg.auth === 'public' ? 'accent' : 'neutral'}>
											{cfg.auth === 'public' ? m.database_function_public() : m.database_function_auth()}
										</Badge>
									</div>
									<p class="ds-code-line">/functions/{name}</p>
									<div class="ds-meta-row">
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
						<div class="ds-loading" role="status" aria-label={m.database_loading()}>
							<Skeleton shape="line" width="38%" height="14px" />
							<Skeleton shape="card" height="110px" />
						</div>
					{:else if !relayReady}
						<StateBanner
							kind="empty"
							title={m.database_auth_empty_title()}
							detail={m.database_auth_drizzle_body()}
						/>
					{:else}
						{#if missingSecrets.length > 0}
							<div class="ds-warn-card" role="status">
								<div class="ds-warn-body">
									<span class="ds-warn-icon" aria-hidden="true">
										<Icon icon={AlertTriangle} size={15} />
									</span>
									<span class="ds-warn-text">
										{m.database_auth_missing_secrets({ names: missingSecrets.join(', ') })}
									</span>
								</div>
								<div class="ds-warn-foot">
									<Button variant="secondary" size="sm" onclick={onOpenSecrets}>
										<Icon icon={KeyRound} size={13} />
										<span>{m.database_auth_open_secrets()}</span>
									</Button>
								</div>
							</div>
						{/if}

						<div class="ds-stack-sm">
							<div class="ds-sec-head">
								<h3 class="ds-sec-title">{m.database_auth_methods()}</h3>
								<Badge tone="neutral">{authMethods.length}</Badge>
							</div>
							{#if authMethods.length === 0}
								<StateBanner
									kind="empty"
									title={m.database_auth_empty_title()}
									detail={m.database_auth_empty_body()}
								/>
							{:else}
								<div class="ds-tag-row">
									{#each authMethods as method (method)}
										<Badge tone="accent">{method}</Badge>
									{/each}
								</div>
							{/if}
						</div>

						{#if relayReady.auth.oidc?.length}
							<div class="ds-stack-sm">
								<div class="ds-sec-head">
									<h3 class="ds-sec-title">{m.database_auth_oidc()}</h3>
									<Badge tone="neutral">{relayReady.auth.oidc.length}</Badge>
								</div>
								<div class="ds-card-list">
									{#each relayReady.auth.oidc as provider (provider.id)}
										<div class="ds-item-card">
											<span class="ds-mono-title">{provider.id}</span>
											<span class="ds-code-line">{provider.issuer}</span>
											<span class="ds-code-key">{provider.client_id}</span>
										</div>
									{/each}
								</div>
							</div>
						{/if}

						{#if relayReady.auth.session_ttl_days || relayReady.auth.smtp}
							<div class="ds-meta-row">
								{#if relayReady.auth.session_ttl_days}
									<span>{m.database_auth_session_ttl({ days: relayReady.auth.session_ttl_days })}</span>
								{/if}
								{#if relayReady.auth.smtp}
									<span>
										{m.database_auth_smtp({
											host: relayReady.auth.smtp.host,
											port: relayReady.auth.smtp.port,
										})}
									</span>
								{/if}
							</div>
						{/if}

						{#if relayReady.auth.redirect_urls?.length}
							<div class="ds-stack-sm">
								<div class="ds-sec-head">
									<h3 class="ds-sec-title">{m.database_auth_redirects()}</h3>
									<Badge tone="neutral">{relayReady.auth.redirect_urls.length}</Badge>
								</div>
								<div class="ds-item-card">
									{#each relayReady.auth.redirect_urls as redirectUrl (redirectUrl)}
										<span class="ds-code-line">{redirectUrl}</span>
									{/each}
								</div>
							</div>
						{/if}

						<div class="ds-stack-sm">
							<h3 class="ds-sec-title">{m.database_connection_heading()}</h3>
							<div class="ds-conn-card">
								<div class="ds-conn-row">
									<div class="ds-conn-copy">
										<span class="ds-conn-label">{m.database_connection_url()}</span>
										<span class="ds-conn-val">{relayReady.url}</span>
									</div>
									<button
										type="button"
										class="ds-copy-btn"
										data-copy-field="url"
										data-copied={copiedField === 'url' ? 'true' : undefined}
										aria-label={copiedField === 'url' ? m.database_copied() : m.database_copy()}
										onclick={() => void copyText('url', relayReady.url)}
									>
										<span class="ds-copy-stack" aria-hidden="true">
											<span class="ds-copy-glyph" data-shown={copiedField !== 'url' ? 'true' : undefined}>
												<Icon icon={Copy} size={14} />
											</span>
											<span class="ds-copy-glyph" data-shown={copiedField === 'url' ? 'true' : undefined}>
												<Icon icon={Check} size={14} />
											</span>
										</span>
									</button>
								</div>
								<div class="ds-conn-row">
									<div class="ds-conn-copy">
										<span class="ds-conn-label">{m.database_connection_anon_key()}</span>
										<span class="ds-conn-val">{relayReady.anon_key}</span>
									</div>
									<button
										type="button"
										class="ds-copy-btn"
										data-copy-field="key"
										data-copied={copiedField === 'key' ? 'true' : undefined}
										aria-label={copiedField === 'key' ? m.database_copied() : m.database_copy()}
										onclick={() => void copyText('key', relayReady.anon_key)}
									>
										<span class="ds-copy-stack" aria-hidden="true">
											<span class="ds-copy-glyph" data-shown={copiedField !== 'key' ? 'true' : undefined}>
												<Icon icon={Copy} size={14} />
											</span>
											<span class="ds-copy-glyph" data-shown={copiedField === 'key' ? 'true' : undefined}>
												<Icon icon={Check} size={14} />
											</span>
										</span>
									</button>
								</div>
							</div>
						</div>
					{/if}
				{/if}
			</div>
		</div>
	{/if}
</div>

<style>
	.ds-root {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 14px;
		color: var(--nv-text);
	}

	.ds-top {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.ds-top-lead {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.ds-status-card {
		display: flex;
		align-items: flex-start;
		gap: 10px;
		padding: 12px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid color-mix(in oklab, var(--nv-info) 32%, transparent);
		background: var(--nv-info-soft);
	}

	.ds-status-dot {
		width: 8px;
		height: 8px;
		margin-top: 6px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-info);
	}

	.ds-status-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.ds-status-title {
		font-size: var(--nv-text-body);
		font-weight: 600;
		color: var(--nv-text);
	}

	.ds-status-detail {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.ds-layout {
		display: flex;
		min-width: 0;
		min-height: 0;
		flex: 1;
		flex-direction: row;
		gap: 16px;
	}

	.ds-layout[data-compact='true'] {
		flex-direction: column;
		gap: 12px;
	}

	.ds-nav {
		display: flex;
		width: 176px;
		flex-shrink: 0;
		flex-direction: column;
		gap: 4px;
		padding-inline-end: 12px;
		border-inline-end: 1px solid var(--nv-border);
	}

	.ds-layout[data-compact='true'] .ds-nav {
		width: 100%;
		flex-direction: row;
		overflow-x: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		padding-inline-end: 0;
		padding-bottom: 10px;
		border-inline-end: 0;
		border-bottom: 1px solid var(--nv-border);
	}

	.ds-nav-btn {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-height: 36px;
		padding: 0 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		font-weight: 500;
		white-space: nowrap;
		flex-shrink: 0;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ds-nav-btn:active {
		transform: scale(0.97);
	}

	.ds-nav-btn[data-active='true'] {
		background: var(--nv-accent-soft);
		border-color: color-mix(in oklab, var(--nv-accent) 45%, transparent);
		color: var(--nv-text);
		font-weight: 600;
	}

	.ds-nav-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.ds-nav-btn[data-active='true'] .ds-nav-icon {
		color: var(--nv-accent-text);
	}

	.ds-nav-label {
		min-width: 0;
	}

	.ds-nav-count {
		margin-inline-start: auto;
		font-size: var(--nv-text-meta);
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ds-nav-count[data-warn='true'] {
		color: var(--nv-warn);
	}

	.ds-stage {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 12px;
	}

	.ds-loading {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.ds-stack {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
	}

	.ds-stack-sm {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 0;
	}

	.ds-chip-row {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		min-width: 0;
	}

	.ds-table-chip {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-height: 36px;
		padding: 6px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		cursor: pointer;
		box-shadow: var(--nv-specular);
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ds-table-chip:active {
		transform: scale(0.97);
	}

	.ds-table-chip[data-selected='true'] {
		background: var(--nv-accent-soft);
		border-color: var(--nv-accent);
	}

	.ds-table-chip-name {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-weight: 600;
	}

	.ds-table-chip-rows {
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ds-table-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding-bottom: 10px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ds-table-meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.ds-table-controls {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.ds-mono-title {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-body);
		font-weight: 600;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.ds-sec-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.ds-sec-head-left {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.ds-sec-title {
		margin: 0;
		font-size: var(--nv-text-meta);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--nv-text-3);
	}

	.ds-table-wrap {
		width: 100%;
		max-width: 100%;
		overflow-x: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.ds-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--nv-text-body);
		font-variant-numeric: tabular-nums;
	}

	.ds-table th,
	.ds-table td {
		padding: 9px 12px;
		text-align: start;
		border-bottom: 1px solid var(--nv-border);
		white-space: nowrap;
	}

	.ds-table th {
		background: var(--nv-rail);
		color: var(--nv-text-3);
		font-size: var(--nv-text-meta);
		font-weight: 600;
	}

	.ds-table tbody tr:last-child td {
		border-bottom: 0;
	}

	.ds-cell-strong {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-weight: 600;
		color: var(--nv-text);
	}

	.ds-cell-muted {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		color: var(--nv-text-2);
	}

	.ds-cell-subtle {
		color: var(--nv-text-3);
	}

	.ds-cell-editable {
		padding: 4px 6px;
	}

	.ds-cell-btn {
		display: block;
		width: 100%;
		min-height: 28px;
		max-width: 280px;
		padding: 2px 8px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		text-align: start;
		overflow: hidden;
		text-overflow: ellipsis;
		cursor: text;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.ds-cell-input {
		width: 100%;
		min-width: 96px;
		min-height: 30px;
		padding: 2px 8px;
		border-radius: var(--nv-r-xs);
		border: 1px solid var(--nv-accent);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-body);
		outline: none;
		box-shadow: 0 0 0 3px var(--nv-accent-soft);
	}

	.ds-meta-line {
		margin: 0;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ds-note-box {
		display: flex;
		align-items: flex-start;
		gap: 8px;
		margin: 0;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.ds-note-icon {
		display: inline-flex;
		margin-top: 2px;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.ds-actions {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: 8px;
	}

	.ds-quick-row {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.ds-quick-chip {
		display: inline-flex;
		align-items: center;
		min-height: 30px;
		padding: 0 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.ds-sql-card {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.ds-sql-input {
		width: 100%;
		min-height: 112px;
		padding: 12px 14px;
		border: 0;
		background: var(--nv-bg);
		color: var(--nv-text);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 16px;
		line-height: 1.5;
		resize: vertical;
		box-sizing: border-box;
	}

	.ds-sql-input:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	.ds-sql-foot {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.ds-sql-meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
		min-width: 0;
	}

	.ds-sql-cta {
		display: flex;
		justify-content: flex-end;
	}

	.ds-card-list {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ds-item-card {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 12px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.ds-item-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.ds-meta-row {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.ds-tag-row {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.ds-mime-pill {
		display: inline-flex;
		align-items: center;
		padding: 2px 8px;
		border-radius: var(--nv-r-xs);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.ds-code-line {
		margin: 0;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.ds-code-key {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		overflow-wrap: anywhere;
	}

	.ds-warn-card {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid color-mix(in oklab, var(--nv-warn) 38%, transparent);
		background: var(--nv-warn-soft);
	}

	.ds-warn-body {
		display: flex;
		align-items: flex-start;
		gap: 10px;
		padding: 12px 14px;
	}

	.ds-warn-icon {
		display: inline-flex;
		margin-top: 2px;
		flex-shrink: 0;
		color: var(--nv-warn);
	}

	.ds-warn-text {
		min-width: 0;
		flex: 1;
		font-size: var(--nv-text-body);
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.ds-warn-foot {
		display: flex;
		justify-content: flex-end;
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.ds-conn-card {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.ds-conn-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 12px 14px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ds-conn-row:last-child {
		border-bottom: 0;
	}

	.ds-conn-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.ds-conn-label {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.ds-conn-val {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		color: var(--nv-text);
	}

	.ds-copy-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		flex-shrink: 0;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ds-copy-btn[data-copied='true'] {
		border-color: var(--nv-accent);
		color: var(--nv-accent-text);
	}

	.ds-copy-btn:active {
		transform: scale(0.95);
	}

	.ds-copy-stack {
		display: grid;
		place-items: center;
	}

	.ds-copy-glyph {
		grid-area: 1 / 1;
		display: inline-flex;
		opacity: 0;
		transition: opacity var(--nv-dur-base) var(--nv-ease-out);
	}

	.ds-copy-glyph[data-shown='true'] {
		opacity: 1;
	}

	@media (prefers-reduced-motion: no-preference) {
		.ds-copy-glyph {
			transform: scale(0.45);
			filter: blur(3px);
			transition:
				opacity var(--nv-dur-base) var(--nv-ease-out),
				transform var(--nv-dur-base) var(--nv-ease-out),
				filter var(--nv-dur-base) var(--nv-ease-out);
		}

		.ds-copy-glyph[data-shown='true'] {
			transform: scale(1);
			filter: blur(0);
		}
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-nav-btn:hover:not([data-active='true']) {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}

		.ds-table-chip:hover:not([data-selected='true']),
		.ds-quick-chip:hover,
		.ds-copy-btn:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}

		.ds-cell-btn:hover {
			background: var(--nv-surface-hover);
		}
	}

	@container (max-width: 640px) {
		.ds-layout {
			flex-direction: column;
			gap: 12px;
		}

		.ds-nav {
			width: 100%;
			flex-direction: row;
			overflow-x: auto;
			overscroll-behavior: contain;
			touch-action: pan-x pan-y;
			padding-inline-end: 0;
			padding-bottom: 10px;
			border-inline-end: 0;
			border-bottom: 1px solid var(--nv-border);
		}
	}

	@container (max-width: 440px) {
		.ds-nav-btn {
			min-height: 44px;
			padding: 0 12px;
			border-radius: var(--nv-r-md);
		}

		.ds-table-chip,
		.ds-quick-chip {
			min-height: 44px;
			border-radius: var(--nv-r-md);
		}

		.ds-copy-btn {
			width: 44px;
			height: 44px;
			border-radius: var(--nv-r-md);
		}

		.ds-cell-input {
			font-size: 16px;
			min-height: 36px;
		}

		.ds-actions {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			gap: 8px;
		}

		.ds-sql-cta,
		.ds-warn-foot {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
			width: 100%;
		}

		.ds-actions :global(.nv-btn),
		.ds-sql-cta :global(.nv-btn),
		.ds-warn-foot :global(.nv-btn),
		.ds-table-controls :global(.nv-btn),
		.ds-top :global(.nv-btn) {
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}

		.ds-top :global(.nv-btn[data-icon-only='true']) {
			width: 44px;
		}

		.ds-root :global(.nv-seg-opt) {
			min-height: 38px;
			height: auto;
			font-size: var(--nv-text-control);
		}
	}
</style>
