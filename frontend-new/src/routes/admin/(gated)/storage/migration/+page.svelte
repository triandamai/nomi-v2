<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import {
		AlertTriangle,
		ArrowRightLeft,
		CheckCircle2,
		ExternalLink,
		Eye,
		EyeOff,
		PlugZap,
		Search,
		Trash2,
	} from '@lucide/svelte';
	import { browser } from '$app/environment';
	import { invalidateAll } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { full } from '$lib/admin/format';
	import {
		defaultEndpointInput,
		filterScannedUsers,
		formatBytes,
		humanizeMigrationProblem,
		summarizeSelection,
		validateEndpointInput,
		type CategoryCounts,
		type EndpointTestResponse,
		type EndpointValidationErrors,
		type MigrationJobView,
		type MigrationPhase,
		type MigrationStatusResponse,
		type S3EndpointInput,
		type ScanReport,
	} from '$lib/admin/storageMigration';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import '$lib/ui/tokens.css';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Card from '$lib/ui/primitives/Card.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	let { data } = $props();

	const language = getLocale();
	const currentConfigured = $derived(
		data.status.ok ? data.status.data.current_s3.configured : false,
	);
	const canManage = $derived(data.status.ok ? data.status.data.can_manage : false);
	const currentS3 = $derived(data.status.ok ? data.status.data.current_s3 : null);

	let source = $state<S3EndpointInput>(defaultEndpointInput(false));
	let destination = $state<S3EndpointInput>(
		defaultEndpointInput(untrack(() => (data.status.ok ? data.status.data.current_s3.configured : false))),
	);
	let showSourceSecret = $state(false);
	let showDestSecret = $state(false);

	let sourceTouched = $state({ bucket: false, access_key_id: false, secret_access_key: false });
	let destTouched = $state({ bucket: false, access_key_id: false, secret_access_key: false });
	let submitAttempted = $state(false);

	let sourceTestLoading = $state(false);
	let sourceTestResult = $state<EndpointTestResponse | null>(null);
	let destTestLoading = $state(false);
	let destTestResult = $state<EndpointTestResponse | null>(null);

	let skipExisting = $state(true);
	let includePublicAssets = $state(false);
	let deleteFromSource = $state(false);

	let scanning = $state(false);
	let scanError = $state<string | null>(null);
	let scanResult = $state<ScanReport | null>(null);

	let userSearch = $state('');
	let selectedUsers = $state<Set<string>>(new Set());

	let confirmOpen = $state(false);
	let starting = $state(false);
	let cancelling = $state(false);
	let clearing = $state(false);
	let actionError = $state<string | null>(null);
	let liveAnnouncement = $state('');
	let retryingLoad = $state(false);

	let activeJob = $state<MigrationJobView | null>(
		untrack(() => (data.status.ok ? data.status.data.job : null)),
	);

	$effect(() => {
		if (data.status.ok) {
			activeJob = data.status.data.job;
		}
	});

	function detectTheme(pref: string | undefined): 'light' | 'dark' {
		if (browser) {
			const attr = document.documentElement.dataset.theme;
			if (attr === 'light' || attr === 'dark') return attr;
			return window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
		}
		return pref === 'light' ? 'light' : 'dark';
	}

	let resolvedTheme = $state<'light' | 'dark'>(detectTheme(untrack(() => data.theme)));

	onMount(() => {
		resolvedTheme = detectTheme(data.theme);
		const observer = new MutationObserver(() => {
			resolvedTheme = detectTheme(data.theme);
		});
		observer.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
		const media = window.matchMedia('(prefers-color-scheme: light)');
		const onMedia = () => {
			resolvedTheme = detectTheme(data.theme);
		};
		media.addEventListener('change', onMedia);
		return () => {
			observer.disconnect();
			media.removeEventListener('change', onMedia);
		};
	});

	$effect(() => {
		const job = activeJob;
		if (!browser || !job || (job.phase !== 'scanning' && job.phase !== 'running')) return;

		let stopped = false;
		const timer = setInterval(async () => {
			if (stopped) return;
			try {
				const res = await fetch('/admin/storage/migration/status');
				if (!res.ok) return;
				const next = (await res.json()) as MigrationStatusResponse;
				if (!stopped) {
					const prevPhase = activeJob?.phase;
					activeJob = next.job;
					if (next.job && next.job.phase !== prevPhase && (next.job.phase === 'completed' || next.job.phase === 'cancelled' || next.job.phase === 'failed')) {
						liveAnnouncement = phaseLabel(next.job.phase);
					}
				}
			} catch {
				void 0;
			}
		}, 1500);

		return () => {
			stopped = true;
			clearInterval(timer);
		};
	});

	const modeOptions = $derived([
		{ value: 'custom', label: m.admin_storage_migration_mode_custom() },
		{ value: 'current', label: m.admin_storage_migration_mode_current() },
	]);

	function fieldErrorText(
		errors: EndpointValidationErrors,
		key: keyof EndpointValidationErrors,
		show: boolean,
	): string | undefined {
		if (!show) return undefined;
		const err = errors[key];
		if (!err) return undefined;
		return err === 'current_not_configured'
			? m.admin_storage_migration_err_current_missing()
			: m.admin_storage_migration_err_required();
	}

	const rawSourceErrors = $derived(validateEndpointInput(source, currentConfigured));
	const rawDestErrors = $derived(validateEndpointInput(destination, currentConfigured));

	const sourceBucketErr = $derived(
		fieldErrorText(rawSourceErrors, 'bucket', submitAttempted || sourceTouched.bucket),
	);
	const sourceAccessErr = $derived(
		fieldErrorText(rawSourceErrors, 'access_key_id', submitAttempted || sourceTouched.access_key_id),
	);
	const sourceSecretErr = $derived(
		fieldErrorText(
			rawSourceErrors,
			'secret_access_key',
			submitAttempted || sourceTouched.secret_access_key,
		),
	);
	const sourceCurrentErr = $derived(
		fieldErrorText(rawSourceErrors, 'use_current', submitAttempted || source.use_current),
	);

	const destBucketErr = $derived(
		fieldErrorText(rawDestErrors, 'bucket', submitAttempted || destTouched.bucket),
	);
	const destAccessErr = $derived(
		fieldErrorText(rawDestErrors, 'access_key_id', submitAttempted || destTouched.access_key_id),
	);
	const destSecretErr = $derived(
		fieldErrorText(
			rawDestErrors,
			'secret_access_key',
			submitAttempted || destTouched.secret_access_key,
		),
	);
	const destCurrentErr = $derived(
		fieldErrorText(rawDestErrors, 'use_current', submitAttempted || destination.use_current),
	);

	const visibleScannedUsers = $derived(
		scanResult ? filterScannedUsers(scanResult.users, userSearch) : [],
	);

	const selectionSummary = $derived(
		scanResult
			? summarizeSelection(scanResult, selectedUsers, includePublicAssets)
			: { selectedUsers: 0, files: 0, bytes: 0, alreadyInDestination: 0, toCopy: 0 },
	);

	const jobRunning = $derived(
		activeJob !== null && (activeJob.phase === 'scanning' || activeJob.phase === 'running'),
	);

	const uidBase = $props.id();

	function phaseTone(phase: MigrationPhase): 'neutral' | 'accent' | 'warn' | 'danger' {
		if (phase === 'completed') return 'accent';
		if (phase === 'failed') return 'danger';
		if (phase === 'cancelled' || phase === 'scanning') return 'warn';
		return 'accent';
	}

	function phaseLabel(phase: MigrationPhase): string {
		if (phase === 'scanning') return m.admin_storage_migration_phase_scanning();
		if (phase === 'running') return m.admin_storage_migration_phase_running();
		if (phase === 'completed') return m.admin_storage_migration_phase_completed();
		if (phase === 'cancelled') return m.admin_storage_migration_phase_cancelled();
		return m.admin_storage_migration_phase_failed();
	}

	function categoryTags(cats: CategoryCounts): string[] {
		const tags: string[] = [];
		const projects = cats.project_file + cats.project_version + cats.project_artifact + cats.project_seo;
		if (projects > 0) tags.push(m.admin_storage_migration_cat_projects({ count: String(projects) }));
		if (cats.project_publish > 0) tags.push(m.admin_storage_migration_cat_publishes({ count: String(cats.project_publish) }));
		if (cats.attachment > 0) tags.push(m.admin_storage_migration_cat_attachments({ count: String(cats.attachment) }));
		if (cats.avatar > 0) tags.push(m.admin_storage_migration_cat_avatars({ count: String(cats.avatar) }));
		if (cats.voice > 0) tags.push(m.admin_storage_migration_cat_voice({ count: String(cats.voice) }));
		const design = cats.design_image + cats.design_export;
		if (design > 0) tags.push(m.admin_storage_migration_cat_design({ count: String(design) }));
		const other = cats.agent_plan + cats.data_export;
		if (other > 0) tags.push(m.admin_storage_migration_cat_other({ count: String(other) }));
		return tags;
	}

	async function callRun<T>(op: string, payload: unknown): Promise<{ ok: true; data: T } | { ok: false; message: string }> {
		try {
			const res = await fetch('/admin/storage/migration/run', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ op, payload }),
			});
			const text = await res.text().catch(() => '');
			let parsed: Record<string, unknown> | null = null;
			if (text) {
				try {
					parsed = JSON.parse(text) as Record<string, unknown>;
				} catch {
					parsed = null;
				}
			}
			if (!res.ok) {
				const errMsg = parsed && typeof parsed.error === 'string' ? parsed.error : text;
				return { ok: false, message: humanizeMigrationProblem({ status: res.status, message: errMsg }) };
			}
			return { ok: true, data: parsed as T };
		} catch {
			return { ok: false, message: humanizeMigrationProblem({ status: 503, message: '' }) };
		}
	}

	async function testEndpoint(side: 'source' | 'destination') {
		submitAttempted = true;
		const endpoint = side === 'source' ? source : destination;
		const errs = validateEndpointInput(endpoint, currentConfigured);
		if (Object.keys(errs).length > 0) return;

		if (side === 'source') {
			sourceTestLoading = true;
			sourceTestResult = null;
		} else {
			destTestLoading = true;
			destTestResult = null;
		}

		const res = await callRun<EndpointTestResponse>('test', {
			endpoint,
			mode: side === 'source' ? 'read' : 'write',
		});

		if (side === 'source') {
			sourceTestLoading = false;
			sourceTestResult = res.ok
				? res.data.success
					? res.data
					: { ...res.data, message: humanizeMigrationProblem({ message: res.data.message }) }
				: { success: false, bucket: null, message: res.message };
		} else {
			destTestLoading = false;
			destTestResult = res.ok
				? res.data.success
					? res.data
					: { ...res.data, message: humanizeMigrationProblem({ message: res.data.message }) }
				: { success: false, bucket: null, message: res.message };
		}
	}

	async function handleScan(event: SubmitEvent) {
		event.preventDefault();
		if (!canManage || scanning) return;
		submitAttempted = true;
		scanError = null;
		actionError = null;
		sourceTestResult = null;
		destTestResult = null;

		if (Object.keys(rawSourceErrors).length > 0 || Object.keys(rawDestErrors).length > 0) {
			return;
		}

		scanning = true;
		const res = await callRun<ScanReport>('scan', {
			source,
			destination,
			include_public_assets: includePublicAssets,
			skip_existing: skipExisting,
		});
		scanning = false;

		if (!res.ok) {
			scanError = res.message;
			return;
		}

		scanResult = res.data;
		selectedUsers = new Set(res.data.users.map((u) => u.user_id));
	}

	function toggleUser(userId: string, checked: boolean) {
		const next = new Set(selectedUsers);
		if (checked) next.add(userId);
		else next.delete(userId);
		selectedUsers = next;
	}

	function selectAllVisible() {
		const next = new Set(selectedUsers);
		for (const u of visibleScannedUsers) next.add(u.user_id);
		selectedUsers = next;
	}

	function clearSelection() {
		selectedUsers = new Set();
	}

	async function startMigration() {
		if (!canManage || starting || !scanResult) return;
		starting = true;
		actionError = null;

		const allSelected = selectedUsers.size === scanResult.users.length;
		const res = await callRun<MigrationJobView>('start', {
			source,
			destination,
			include_public_assets: includePublicAssets,
			delete_from_source: deleteFromSource,
			skip_existing: skipExisting,
			user_ids: allSelected ? null : [...selectedUsers],
		});

		starting = false;
		if (!res.ok) {
			actionError = res.message;
			return;
		}

		confirmOpen = false;
		activeJob = res.data;
		liveAnnouncement = m.admin_storage_migration_phase_running();
	}

	async function cancelJob() {
		if (!canManage || cancelling) return;
		cancelling = true;
		actionError = null;
		const res = await callRun<MigrationJobView>('cancel', {});
		cancelling = false;
		if (!res.ok) {
			actionError = res.message;
			return;
		}
		activeJob = res.data;
		liveAnnouncement = m.admin_storage_migration_phase_cancelled();
	}

	async function clearReport() {
		if (!canManage || clearing) return;
		clearing = true;
		actionError = null;
		const res = await callRun<{ cleared: boolean }>('clear', {});
		clearing = false;
		if (!res.ok) {
			actionError = res.message;
			return;
		}
		activeJob = null;
	}

	async function retryPageLoad() {
		retryingLoad = true;
		try {
			await invalidateAll();
		} finally {
			retryingLoad = false;
		}
	}
</script>

<div class="sm-root" data-nv-root data-theme={resolvedTheme}>
	<header class="sm-header">
		<div class="sm-heading">
			<div class="sm-title-row">
				<h1 class="sm-title">{m.admin_page_storage_migration()}</h1>
				<Badge tone="warn" dot>{m.admin_storage_migration_badge()}</Badge>
			</div>
			<p class="sm-intro">{m.admin_storage_migration_intro()}</p>
		</div>
		<Button variant="secondary" size="md" href="/admin/configuration" class="sm-config-btn">
			<span>{m.admin_storage_migration_config_link()}</span>
		</Button>
	</header>

	<div class="sr-only" role="status" aria-live="polite">{liveAnnouncement}</div>

	{#if !data.status.ok}
		<StateBanner
			kind="error"
			title={m.admin_storage_migration_load_failed()}
			detail={humanizeMigrationProblem(data.status.problem)}
			actionLabel={retryingLoad ? undefined : m.admin_storage_migration_retry()}
			onAction={retryPageLoad}
		/>
	{:else}
		{#if !canManage}
			<StateBanner kind="offline" title={m.admin_storage_migration_readonly()} />
		{/if}

		<form class="sm-stack" onsubmit={handleScan} novalidate>
			<div class="sm-two-col">
				<Card padding="md">
					<fieldset class="sm-fieldset" disabled={!canManage || scanning || jobRunning}>
						<legend class="sm-legend">{m.admin_storage_migration_source_title()}</legend>
						<p class="sm-card-desc">{m.admin_storage_migration_source_desc()}</p>

						<Segmented
							ariaLabel={m.admin_storage_migration_mode_aria()}
							size="sm"
							options={modeOptions}
							value={source.use_current ? 'current' : 'custom'}
							onchange={(val) => {
								source.use_current = val === 'current';
								sourceTestResult = null;
							}}
						/>

						{#if source.use_current}
							<div class="sm-current-box">
								{#if currentS3?.configured}
									<p class="sm-current-line">{m.admin_storage_migration_current_summary({ bucket: currentS3.bucket ?? '' })}</p>
									{#if currentS3.endpoint_url}
										<p class="sm-current-meta">{m.admin_storage_migration_current_endpoint({ endpoint: currentS3.endpoint_url })}</p>
									{:else if currentS3.region}
										<p class="sm-current-meta">{m.admin_storage_migration_current_region({ region: currentS3.region })}</p>
									{/if}
								{:else}
									<p class="sm-current-missing">{m.admin_storage_migration_current_missing()}</p>
								{/if}
								{#if sourceCurrentErr}
									<p class="sm-field-err" role="alert">{sourceCurrentErr}</p>
								{/if}
							</div>
						{:else}
							<div class="sm-fields">
								<Input
									label={m.admin_storage_migration_bucket()}
									name="source_bucket"
									bind:value={source.bucket}
									required
									autocomplete="off"
									error={sourceBucketErr}
									oninput={() => {
										if (sourceTestResult) sourceTestResult = null;
									}}
								/>
								<Input
									label={m.admin_storage_migration_region()}
									name="source_region"
									bind:value={source.region}
									helper={m.admin_storage_migration_region_helper()}
									autocomplete="off"
								/>
								<Input
									label={m.admin_storage_migration_endpoint()}
									name="source_endpoint_url"
									bind:value={source.endpoint_url}
									placeholder="https://s3.example.com"
									helper={m.admin_storage_migration_endpoint_helper()}
									autocomplete="off"
								/>
								<Input
									label={m.admin_storage_migration_access_key()}
									name="source_access_key_id"
									bind:value={source.access_key_id}
									required
									autocomplete="off"
									error={sourceAccessErr}
								/>
								<div class="sm-secret-field">
									<label class="sm-label" for={`${uidBase}-src-secret`}>
										{m.admin_storage_migration_secret_key()}
									</label>
									<div class="sm-secret-row" data-invalid={sourceSecretErr ? 'true' : undefined}>
										<input
											id={`${uidBase}-src-secret`}
											name="source_secret_access_key"
											type={showSourceSecret ? 'text' : 'password'}
											value={source.secret_access_key}
											oninput={(e) => {
												source.secret_access_key = e.currentTarget.value;
											}}
											autocomplete="off"
											autocapitalize="none"
											spellcheck="false"
											required
											aria-invalid={sourceSecretErr ? 'true' : undefined}
											aria-describedby={sourceSecretErr ? `${uidBase}-src-secret-err` : undefined}
											onblur={() => (sourceTouched.secret_access_key = true)}
											class="sm-secret-input"
										/>
										<button
											type="button"
											class="sm-secret-btn"
											aria-pressed={showSourceSecret}
											aria-label={showSourceSecret ? m.admin_storage_migration_hide_secret() : m.admin_storage_migration_show_secret()}
											onclick={() => (showSourceSecret = !showSourceSecret)}
										>
											<Icon icon={showSourceSecret ? EyeOff : Eye} size={15} />
										</button>
									</div>
									{#if sourceSecretErr}
										<span id={`${uidBase}-src-secret-err`} class="sm-field-err">{sourceSecretErr}</span>
									{/if}
								</div>
							</div>
						{/if}

						<div class="sm-card-actions">
							<Button
								type="button"
								variant="secondary"
								size="sm"
								loading={sourceTestLoading}
								disabled={!canManage || scanning || jobRunning}
								onclick={() => testEndpoint('source')}
							>
								<Icon icon={PlugZap} size={14} />
								<span>{sourceTestLoading ? m.admin_storage_migration_testing() : m.admin_storage_migration_test_read()}</span>
							</Button>
							{#if sourceTestResult}
								<p class="sm-test-msg" data-ok={sourceTestResult.success} role="status">
									{sourceTestResult.message}
								</p>
							{/if}
						</div>
					</fieldset>
				</Card>

				<Card padding="md">
					<fieldset class="sm-fieldset" disabled={!canManage || scanning || jobRunning}>
						<legend class="sm-legend">{m.admin_storage_migration_dest_title()}</legend>
						<p class="sm-card-desc">{m.admin_storage_migration_dest_desc()}</p>

						<Segmented
							ariaLabel={m.admin_storage_migration_mode_aria()}
							size="sm"
							options={modeOptions}
							value={destination.use_current ? 'current' : 'custom'}
							onchange={(val) => {
								destination.use_current = val === 'current';
								destTestResult = null;
							}}
						/>

						{#if destination.use_current}
							<div class="sm-current-box">
								{#if currentS3?.configured}
									<p class="sm-current-line">{m.admin_storage_migration_current_summary({ bucket: currentS3.bucket ?? '' })}</p>
									{#if currentS3.endpoint_url}
										<p class="sm-current-meta">{m.admin_storage_migration_current_endpoint({ endpoint: currentS3.endpoint_url })}</p>
									{:else if currentS3.region}
										<p class="sm-current-meta">{m.admin_storage_migration_current_region({ region: currentS3.region })}</p>
									{/if}
								{:else}
									<p class="sm-current-missing">{m.admin_storage_migration_current_missing()}</p>
								{/if}
								{#if destCurrentErr}
									<p class="sm-field-err" role="alert">{destCurrentErr}</p>
								{/if}
							</div>
						{:else}
							<div class="sm-fields">
								<Input
									label={m.admin_storage_migration_bucket()}
									name="dest_bucket"
									bind:value={destination.bucket}
									required
									autocomplete="off"
									error={destBucketErr}
									oninput={() => {
										if (destTestResult) destTestResult = null;
									}}
								/>
								<Input
									label={m.admin_storage_migration_region()}
									name="dest_region"
									bind:value={destination.region}
									helper={m.admin_storage_migration_region_helper()}
									autocomplete="off"
								/>
								<Input
									label={m.admin_storage_migration_endpoint()}
									name="dest_endpoint_url"
									bind:value={destination.endpoint_url}
									placeholder="https://s3.example.com"
									helper={m.admin_storage_migration_endpoint_helper()}
									autocomplete="off"
								/>
								<Input
									label={m.admin_storage_migration_access_key()}
									name="dest_access_key_id"
									bind:value={destination.access_key_id}
									required
									autocomplete="off"
									error={destAccessErr}
								/>
								<div class="sm-secret-field">
									<label class="sm-label" for={`${uidBase}-dst-secret`}>
										{m.admin_storage_migration_secret_key()}
									</label>
									<div class="sm-secret-row" data-invalid={destSecretErr ? 'true' : undefined}>
										<input
											id={`${uidBase}-dst-secret`}
											name="dest_secret_access_key"
											type={showDestSecret ? 'text' : 'password'}
											value={destination.secret_access_key}
											oninput={(e) => {
												destination.secret_access_key = e.currentTarget.value;
											}}
											autocomplete="off"
											autocapitalize="none"
											spellcheck="false"
											required
											aria-invalid={destSecretErr ? 'true' : undefined}
											aria-describedby={destSecretErr ? `${uidBase}-dst-secret-err` : undefined}
											onblur={() => (destTouched.secret_access_key = true)}
											class="sm-secret-input"
										/>
										<button
											type="button"
											class="sm-secret-btn"
											aria-pressed={showDestSecret}
											aria-label={showDestSecret ? m.admin_storage_migration_hide_secret() : m.admin_storage_migration_show_secret()}
											onclick={() => (showDestSecret = !showDestSecret)}
										>
											<Icon icon={showDestSecret ? EyeOff : Eye} size={15} />
										</button>
									</div>
									{#if destSecretErr}
										<span id={`${uidBase}-dst-secret-err`} class="sm-field-err">{destSecretErr}</span>
									{/if}
								</div>
								<Input
									label={m.admin_storage_migration_public_url_base()}
									name="dest_public_url_base"
									bind:value={destination.public_url_base}
									helper={m.admin_storage_migration_public_url_helper()}
									autocomplete="off"
								/>
							</div>
						{/if}

						<div class="sm-card-actions">
							<Button
								type="button"
								variant="secondary"
								size="sm"
								loading={destTestLoading}
								disabled={!canManage || scanning || jobRunning}
								onclick={() => testEndpoint('destination')}
							>
								<Icon icon={PlugZap} size={14} />
								<span>{destTestLoading ? m.admin_storage_migration_testing() : m.admin_storage_migration_test_write()}</span>
							</Button>
							{#if destTestResult}
								<p class="sm-test-msg" data-ok={destTestResult.success} role="status">
									{destTestResult.message}
								</p>
							{/if}
						</div>
					</fieldset>
				</Card>
			</div>

			<Card padding="md">
				<fieldset class="sm-fieldset" disabled={!canManage || scanning || jobRunning}>
					<legend class="sm-legend">{m.admin_storage_migration_options_title()}</legend>
					<div class="sm-options-list">
						<Checkbox label={m.admin_storage_migration_skip_existing()} bind:checked={skipExisting} />
						<Checkbox label={m.admin_storage_migration_include_public()} bind:checked={includePublicAssets} />
						<Checkbox label={m.admin_storage_migration_delete_source()} bind:checked={deleteFromSource} />
					</div>

					{#if deleteFromSource}
						<div class="sm-warn-note" role="status">
							<Icon icon={AlertTriangle} size={15} />
							<span>{m.admin_storage_migration_delete_warning()}</span>
						</div>
					{/if}
				</fieldset>

				<div class="sm-form-footer">
					<Button
						type="submit"
						variant="primary"
						size="md"
						loading={scanning}
						disabled={!canManage || jobRunning}
					>
						<Icon icon={Search} size={15} />
						<span>{scanning ? m.admin_storage_migration_scanning() : m.admin_storage_migration_scan_btn()}</span>
					</Button>
				</div>
			</Card>
		</form>

		{#if scanError}
			<StateBanner kind="error" title={scanError} />
		{/if}

		{#if actionError}
			<StateBanner kind="error" title={actionError} />
		{/if}

		{#if scanning}
			<section class="sm-stack" role="status" aria-busy="true" aria-label={m.admin_storage_migration_scan_loading()}>
				<StateBanner kind="loading" title={m.admin_storage_migration_scan_loading()} />
				<div class="sm-kpi-grid">
					{#each [0, 1, 2, 3] as idx (idx)}
						<Card padding="md">
							<div class="sm-skel-col">
								<Skeleton shape="line" width="55%" height="12px" />
								<Skeleton shape="line" width="75%" height="24px" />
							</div>
						</Card>
					{/each}
				</div>
			</section>
		{:else if scanResult}
			<section class="sm-stack" aria-labelledby="sm-users-heading">
				{#if scanResult.source_truncated || scanResult.destination_truncated}
					<StateBanner
						kind="offline"
						title={m.admin_storage_migration_truncated_warning({ count: full(scanResult.total_source_objects, language) })}
					/>
				{/if}

				<div class="sm-kpi-grid">
					<Card padding="md" class="sm-kpi-card">
						<span class="sm-kpi-label">{m.admin_storage_migration_stat_users()}</span>
						<strong class="sm-kpi-val">{full(scanResult.matched_user_count, language)}</strong>
						<span class="sm-kpi-note">{full(scanResult.matched_files, language)} {m.admin_storage_migration_col_files().toLowerCase()}</span>
					</Card>
					<Card padding="md" class="sm-kpi-card">
						<span class="sm-kpi-label">{m.admin_storage_migration_stat_to_copy()}</span>
						<strong class="sm-kpi-val">{full(scanResult.to_copy_files, language)}</strong>
						<span class="sm-kpi-note">{m.admin_storage_migration_stat_already({ count: full(scanResult.already_in_destination_files, language) })}</span>
					</Card>
					<Card padding="md" class="sm-kpi-card">
						<span class="sm-kpi-label">{m.admin_storage_migration_stat_bytes()}</span>
						<strong class="sm-kpi-val">{formatBytes(scanResult.to_copy_bytes)}</strong>
						<span class="sm-kpi-note">{formatBytes(scanResult.matched_bytes)}</span>
					</Card>
					<Card padding="md" class="sm-kpi-card">
						<span class="sm-kpi-label">{m.admin_storage_migration_stat_unmatched()}</span>
						<strong class="sm-kpi-val">{full(scanResult.unmatched.files, language)}</strong>
						{#if scanResult.system_souls.files > 0}
							<span class="sm-kpi-note">{m.admin_storage_migration_stat_souls({ count: full(scanResult.system_souls.files, language) })}</span>
						{/if}
					</Card>
				</div>

				{#if scanResult.public_assets.files > 0}
					<div class="sm-info-strip" role="status">
						<span>
							{m.admin_storage_migration_public_note({
								files: full(scanResult.public_assets.files, language),
								size: formatBytes(scanResult.public_assets.bytes),
								ready: full(scanResult.public_assets.already_in_destination, language),
							})}
						</span>
					</div>
				{/if}

				{#if scanResult.users.length === 0 && (!includePublicAssets || scanResult.public_assets.files === 0)}
					<StateBanner
						kind="empty"
						title={m.admin_storage_migration_empty_title()}
						detail={m.admin_storage_migration_empty_body()}
					/>
				{:else if scanResult.users.length > 0}
					<Card padding="none">
						<div class="sm-table-toolbar">
							<h2 id="sm-users-heading" class="sm-section-title">{m.admin_storage_migration_users_heading()}</h2>
							<div class="sm-table-controls">
								<search class="sm-search-box">
									<Input
										type="search"
										name="user_filter"
										size="sm"
										placeholder={m.admin_storage_migration_search_users()}
										bind:value={userSearch}
									/>
								</search>
								<div class="sm-select-btns">
									<Button type="button" variant="ghost" size="sm" onclick={selectAllVisible}>
										<span>{m.admin_storage_migration_select_all()}</span>
									</Button>
									<Button type="button" variant="ghost" size="sm" onclick={clearSelection}>
										<span>{m.admin_storage_migration_select_none()}</span>
									</Button>
								</div>
							</div>
						</div>

						<div role="region" aria-labelledby="sm-users-heading" class="sm-table-wrap">
							<table class="sm-table">
								<thead>
									<tr>
										<th scope="col" class="sm-col-check">{m.admin_storage_migration_col_select()}</th>
										<th scope="col">{m.admin_storage_migration_col_user()}</th>
										<th scope="col">{m.admin_storage_migration_col_breakdown()}</th>
										<th scope="col" class="sm-num">{m.admin_storage_migration_col_files()}</th>
										<th scope="col" class="sm-num">{m.admin_storage_migration_col_size()}</th>
										<th scope="col">{m.admin_storage_migration_col_action()}</th>
									</tr>
								</thead>
								<tbody>
									{#each visibleScannedUsers as user (user.user_id)}
										<tr>
											<td data-label={m.admin_storage_migration_col_select()}>
												<Checkbox
													label=""
													checked={selectedUsers.has(user.user_id)}
													onchange={(c) => toggleUser(user.user_id, c)}
												/>
											</td>
											<th scope="row" class="sm-row-head">
												<div class="sm-user-cell">
													<span class="sm-user-email">{user.email || user.user_id}</span>
													{#if user.display_name}
														<span class="sm-user-name">{user.display_name}</span>
													{/if}
													<a
														href={`/admin/users/${user.user_id}?tab=storage`}
														target="_blank"
														rel="noopener noreferrer"
														class="sm-user-link"
													>
														<span>{m.admin_storage_migration_view_storage()}</span>
														<Icon icon={ExternalLink} size={12} />
													</a>
												</div>
											</th>
											<td data-label={m.admin_storage_migration_col_breakdown()}>
												<div class="sm-tag-list">
													{#each categoryTags(user.categories) as tag (tag)}
														<Badge tone="neutral">{tag}</Badge>
													{/each}
												</div>
											</td>
											<td data-label={m.admin_storage_migration_col_files()} class="sm-num">
												<div class="sm-file-val">
													<span>{full(user.files, language)}</span>
													{#if user.already_in_destination > 0}
														<span class="sm-cell-sub">{m.admin_storage_migration_already_tag({ count: full(user.already_in_destination, language) })}</span>
													{/if}
												</div>
											</td>
											<td data-label={m.admin_storage_migration_col_size()} class="sm-num">
												{formatBytes(user.bytes)}
											</td>
											<td data-label={m.admin_storage_migration_col_action()}>
												<div class="sm-tag-list">
													{#if user.to_copy === 0 && user.already_in_destination > 0}
														<Badge tone="accent">{m.admin_storage_migration_kpi_skipped()}</Badge>
													{:else}
														<Badge tone="neutral">{full(user.to_copy, language)}</Badge>
													{/if}
													{#if user.avatar_url_needs_update}
														<Badge tone="violet">{m.admin_storage_migration_avatar_fix()}</Badge>
													{/if}
												</div>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>

						<div class="sm-action-bar">
							<span class="sm-selection-copy">
								{m.admin_storage_migration_selected_summary({
									users: full(selectionSummary.selectedUsers, language),
									copy: full(selectionSummary.toCopy, language),
									size: formatBytes(selectionSummary.bytes),
								})}
							</span>
							<Button
								type="button"
								variant={deleteFromSource ? 'danger' : 'primary'}
								size="md"
								disabled={!canManage || jobRunning || (selectionSummary.selectedUsers === 0 && !includePublicAssets)}
								onclick={() => (confirmOpen = true)}
							>
								<Icon icon={deleteFromSource ? Trash2 : ArrowRightLeft} size={15} />
								<span>{m.admin_storage_migration_start_btn()}</span>
							</Button>
						</div>
					</Card>
				{/if}

				{#if scanResult.unmatched.files > 0}
					<details class="sm-details">
						<summary class="sm-details-summary">
							{m.admin_storage_migration_unmatched_summary({ count: full(scanResult.unmatched.files, language) })}
						</summary>
						<div class="sm-details-body">
							<div class="sm-reason-pills">
								<Badge tone="neutral">{m.admin_storage_migration_reason_unknown_user({ count: full(scanResult.unmatched.by_reason.unknown_user, language) })}</Badge>
								<Badge tone="neutral">{m.admin_storage_migration_reason_unknown_project({ count: full(scanResult.unmatched.by_reason.unknown_project, language) })}</Badge>
								<Badge tone="neutral">{m.admin_storage_migration_reason_unknown_session({ count: full(scanResult.unmatched.by_reason.unknown_session, language) })}</Badge>
								<Badge tone="neutral">{m.admin_storage_migration_reason_unrecognized_prefix({ count: full(scanResult.unmatched.by_reason.unrecognized_prefix, language) })}</Badge>
							</div>
							{#if scanResult.unmatched.samples.length > 0}
								<ul class="sm-sample-list">
									{#each scanResult.unmatched.samples as item (item.key)}
										<li class="sm-sample-row">
											<code class="sm-mono">{item.key}</code>
											<span class="sm-kpi-note">{formatBytes(item.size_bytes)} · {item.reason}</span>
										</li>
									{/each}
								</ul>
							{/if}
						</div>
					</details>
				{/if}
			</section>
		{/if}

		{#if activeJob}
			<Card padding="md">
				<section class="sm-stack" aria-labelledby="sm-job-heading">
					<div class="sm-job-head">
						<div class="sm-job-copy">
							<div class="sm-title-row">
								<h2 id="sm-job-heading" class="sm-section-title">{m.admin_storage_migration_job_heading()}</h2>
								<Badge tone={phaseTone(activeJob.phase)} dot>{phaseLabel(activeJob.phase)}</Badge>
							</div>
							<p class="sm-card-desc">
								{activeJob.source_label} → {activeJob.destination_label}
							</p>
						</div>

						<div class="sm-job-actions">
							{#if jobRunning}
								<Button type="button" variant="danger" size="sm" loading={cancelling} onclick={cancelJob}>
									<span>{cancelling ? m.admin_storage_migration_cancelling() : m.admin_storage_migration_cancel_btn()}</span>
								</Button>
							{:else if canManage}
								<Button type="button" variant="secondary" size="sm" loading={clearing} onclick={clearReport}>
									<span>{m.admin_storage_migration_clear_btn()}</span>
								</Button>
							{/if}
						</div>
					</div>

					{#if activeJob.fatal_error}
						<StateBanner kind="error" title={humanizeMigrationProblem({ message: activeJob.fatal_error })} />
					{/if}

					<div class="sm-progress-block">
						<div class="sm-progress-meta">
							<label for={`${uidBase}-progress`} class="sm-label">
								{m.admin_storage_migration_progress_label({
									done: full(activeJob.processed_files, language),
									total: full(activeJob.total_files, language),
								})}
							</label>
							<span class="sm-kpi-note">{formatBytes(activeJob.processed_bytes)} / {formatBytes(activeJob.total_bytes)}</span>
						</div>
						{#if activeJob.phase === 'scanning'}
							<progress id={`${uidBase}-progress`} class="sm-progress" max="1"></progress>
						{:else}
							<progress
								id={`${uidBase}-progress`}
								class="sm-progress"
								max={Math.max(1, activeJob.total_files)}
								value={activeJob.processed_files}
							></progress>
						{/if}
						{#if activeJob.current_key}
							<p class="sm-current-key">{m.admin_storage_migration_current_file({ key: activeJob.current_key })}</p>
						{/if}
					</div>

					<div class="sm-job-kpis">
						<div class="sm-mini-tile">
							<span class="sm-kpi-label">{m.admin_storage_migration_kpi_copied()}</span>
							<strong class="sm-mini-num">{full(activeJob.copied_files, language)}</strong>
						</div>
						<div class="sm-mini-tile">
							<span class="sm-kpi-label">{m.admin_storage_migration_kpi_skipped()}</span>
							<strong class="sm-mini-num">{full(activeJob.skipped_files, language)}</strong>
						</div>
						<div class="sm-mini-tile">
							<span class="sm-kpi-label">{m.admin_storage_migration_kpi_deleted()}</span>
							<strong class="sm-mini-num">{full(activeJob.deleted_source_files, language)}</strong>
						</div>
						<div class="sm-mini-tile">
							<span class="sm-kpi-label">{m.admin_storage_migration_kpi_avatars()}</span>
							<strong class="sm-mini-num">{full(activeJob.avatar_urls_updated, language)}</strong>
						</div>
						<div class="sm-mini-tile">
							<span class="sm-kpi-label">{m.admin_storage_migration_kpi_failed()}</span>
							<strong class="sm-mini-num">{full(activeJob.failed_files, language)}</strong>
						</div>
					</div>

					{#if activeJob.users.length > 0}
						<div role="region" aria-labelledby="sm-job-heading" class="sm-table-wrap">
							<table class="sm-table">
								<thead>
									<tr>
										<th scope="col">{m.admin_storage_migration_col_user()}</th>
										<th scope="col" class="sm-num">{m.admin_storage_migration_col_copied()}</th>
										<th scope="col" class="sm-num">{m.admin_storage_migration_col_skipped()}</th>
										<th scope="col" class="sm-num">{m.admin_storage_migration_col_deleted()}</th>
										<th scope="col" class="sm-num">{m.admin_storage_migration_col_failed()}</th>
										<th scope="col" class="sm-num">{m.admin_storage_migration_col_size()}</th>
									</tr>
								</thead>
								<tbody>
									{#each activeJob.users as u (u.user_id)}
										<tr>
											<th scope="row" class="sm-row-head">
												<div class="sm-user-cell">
													<span class="sm-user-email">{u.email || u.user_id}</span>
													<a
														href={`/admin/users/${u.user_id}?tab=storage`}
														target="_blank"
														rel="noopener noreferrer"
														class="sm-user-link"
													>
														<span>{m.admin_storage_migration_view_storage()}</span>
														<Icon icon={ExternalLink} size={12} />
													</a>
												</div>
											</th>
											<td data-label={m.admin_storage_migration_col_copied()} class="sm-num">{full(u.copied_files, language)}</td>
											<td data-label={m.admin_storage_migration_col_skipped()} class="sm-num">{full(u.skipped_files, language)}</td>
											<td data-label={m.admin_storage_migration_col_deleted()} class="sm-num">{full(u.deleted_source_files, language)}</td>
											<td data-label={m.admin_storage_migration_col_failed()} class="sm-num">{full(u.failed_files, language)}</td>
											<td data-label={m.admin_storage_migration_col_size()} class="sm-num">{formatBytes(u.copied_bytes)}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}

					{#if activeJob.errors.length > 0}
						<details class="sm-details">
							<summary class="sm-details-summary">
								{m.admin_storage_migration_errors_title({ count: full(activeJob.errors.length, language) })}
							</summary>
							<div class="sm-details-body">
								<ul class="sm-sample-list">
									{#each activeJob.errors as err (`${err.step}:${err.key}`)}
										<li class="sm-sample-row">
											<code class="sm-mono">{err.key}</code>
											<span class="sm-field-err">{humanizeMigrationProblem({ message: err.message })}</span>
										</li>
									{/each}
								</ul>
							</div>
						</details>
					{/if}
				</section>
			</Card>
		{/if}
	{/if}

	<Dialog
		bind:open={confirmOpen}
		title={m.admin_storage_migration_confirm_title()}
		subtitle={m.admin_storage_migration_confirm_subtitle()}
		size="md"
	>
		<p class="sm-dialog-text">
			{m.admin_storage_migration_confirm_route({
				files: full(selectionSummary.toCopy, language),
				size: formatBytes(selectionSummary.bytes),
				users: full(selectionSummary.selectedUsers, language),
				source: scanResult?.source_bucket ?? source.bucket,
				destination: scanResult?.destination_bucket ?? destination.bucket,
			})}
		</p>
		{#if deleteFromSource}
			<div class="sm-warn-note" role="status">
				<Icon icon={AlertTriangle} size={15} />
				<span>
					{m.admin_storage_migration_confirm_delete_notice({
						source: scanResult?.source_bucket ?? source.bucket,
					})}
				</span>
			</div>
		{/if}
		{#snippet footer()}
			<div class="sm-dialog-foot">
				<Button type="button" variant="secondary" size="md" onclick={() => (confirmOpen = false)}>
					<span>{m.admin_storage_migration_confirm_cancel()}</span>
				</Button>
				<Button
					type="button"
					variant={deleteFromSource ? 'danger' : 'primary'}
					size="md"
					loading={starting}
					onclick={startMigration}
				>
					{#if deleteFromSource}
						<Icon icon={CheckCircle2} size={15} />
						<span>{m.admin_storage_migration_confirm_move()}</span>
					{:else}
						<Icon icon={ArrowRightLeft} size={15} />
						<span>{m.admin_storage_migration_confirm_run()}</span>
					{/if}
				</Button>
			</div>
		{/snippet}
	</Dialog>
</div>

<style>
	.sm-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 20px;
		background: transparent;
		color: var(--nv-text);
		min-width: 0;
	}

	.sm-header {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-start;
		justify-content: space-between;
		gap: 12px 16px;
	}

	.sm-heading {
		display: flex;
		flex-direction: column;
		gap: 6px;
		min-width: 0;
		flex: 1 1 320px;
	}

	.sm-title-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 10px;
	}

	.sm-title {
		margin: 0;
		font-size: 22px;
		line-height: 1.2;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.sm-intro,
	.sm-card-desc {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.sm-stack {
		display: flex;
		flex-direction: column;
		gap: 16px;
		min-width: 0;
	}

	.sm-two-col {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 16px;
		align-items: stretch;
	}

	.sm-fieldset {
		display: flex;
		flex-direction: column;
		gap: 12px;
		margin: 0;
		padding: 0;
		border: 0;
		min-width: 0;
	}

	.sm-legend {
		padding: 0;
		font-size: var(--nv-text-title);
		font-weight: 600;
		line-height: 1.3;
		color: var(--nv-text);
	}

	.sm-fields {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.sm-current-box {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.sm-current-line {
		margin: 0;
		font-size: 13px;
		font-weight: 500;
		color: var(--nv-text);
		word-break: break-word;
	}

	.sm-current-meta {
		margin: 0;
		font-size: 12px;
		color: var(--nv-text-2);
		word-break: break-all;
	}

	.sm-current-missing {
		margin: 0;
		font-size: 13px;
		color: var(--nv-warn);
	}

	.sm-secret-field {
		display: flex;
		flex-direction: column;
		gap: 6px;
		width: 100%;
	}

	.sm-label {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.sm-secret-row {
		display: flex;
		align-items: center;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-input-border);
		background: var(--nv-bg);
		transition: border-color var(--nv-dur-fast) ease, box-shadow var(--nv-dur-fast) ease;
	}

	.sm-secret-row:focus-within {
		border-color: var(--nv-accent);
		box-shadow: 0 0 0 3px var(--nv-accent-soft);
	}

	.sm-secret-row[data-invalid='true'] {
		border-color: var(--nv-danger);
	}

	.sm-secret-input {
		flex: 1;
		min-width: 0;
		min-height: 36px;
		padding-inline: 12px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13.5px;
		outline: none;
	}

	.sm-secret-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		border: 0;
		border-radius: 0 var(--nv-r-sm) var(--nv-r-sm) 0;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
	}

	.sm-field-err {
		font-size: 12px;
		color: var(--nv-danger);
	}

	.sm-card-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
		margin-top: 4px;
	}

	.sm-test-msg {
		margin: 0;
		font-size: 12.5px;
		line-height: 1.4;
		color: var(--nv-danger);
	}

	.sm-test-msg[data-ok='true'] {
		color: var(--nv-accent-text);
	}

	.sm-options-list {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.sm-warn-note {
		display: flex;
		align-items: flex-start;
		gap: 8px;
		padding: 10px 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid color-mix(in oklab, var(--nv-warn) 35%, transparent);
		background: var(--nv-warn-soft);
		color: var(--nv-text);
		font-size: 12.5px;
		line-height: 1.45;
	}

	.sm-form-footer {
		display: flex;
		justify-content: flex-end;
		margin-top: 14px;
		padding-top: 14px;
		border-top: 1px solid var(--nv-border);
	}

	.sm-kpi-grid {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 12px;
	}

	.sm-job-kpis {
		display: grid;
		grid-template-columns: repeat(5, minmax(0, 1fr));
		gap: 10px;
	}

	.sm-root :global(.sm-kpi-card) {
		display: flex;
		flex-direction: column;
		gap: 6px;
		min-width: 0;
	}

	.sm-mini-tile {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		min-width: 0;
	}

	.sm-kpi-label {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.sm-kpi-val {
		font-size: 24px;
		line-height: 1.15;
		font-weight: 600;
		letter-spacing: -0.02em;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.sm-mini-num {
		font-size: 20px;
		line-height: 1.2;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.sm-kpi-note {
		font-size: 12px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.sm-skel-col {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.sm-info-strip {
		padding: 10px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: 13px;
		color: var(--nv-text-2);
	}

	.sm-table-toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px 12px;
		padding: 14px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.sm-section-title {
		margin: 0;
		font-size: 15px;
		line-height: 1.3;
		font-weight: 600;
		color: var(--nv-text);
	}

	.sm-table-controls {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.sm-search-box {
		min-width: 220px;
		flex: 1 1 220px;
	}

	.sm-select-btns {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}

	.sm-table-wrap {
		container-type: inline-size;
		overflow: auto;
		max-inline-size: 100%;
		-webkit-overflow-scrolling: touch;
		touch-action: pan-x pan-y;
	}

	.sm-table {
		width: 100%;
		border-collapse: separate;
		border-spacing: 0;
		font-size: 13px;
	}

	.sm-table thead th {
		position: sticky;
		inset-block-start: 0;
		z-index: 1;
		padding: 10px 14px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
		text-align: left;
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
		white-space: nowrap;
	}

	.sm-table tbody th,
	.sm-table tbody td {
		padding: 10px 14px;
		border-bottom: 1px solid var(--nv-border);
		vertical-align: top;
		color: var(--nv-text);
	}

	.sm-table tbody tr:last-child th,
	.sm-table tbody tr:last-child td {
		border-bottom: 0;
	}

	.sm-row-head {
		text-align: left;
		font-weight: 500;
		background: var(--nv-surface);
	}

	.sm-col-check {
		width: 48px;
	}

	.sm-num {
		text-align: right;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.sm-file-val {
		display: inline-flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 2px;
	}

	.sm-cell-sub {
		display: block;
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.sm-user-cell {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.sm-user-email {
		font-weight: 500;
		color: var(--nv-text);
		word-break: break-word;
	}

	.sm-user-name {
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.sm-user-link {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		width: fit-content;
		font-size: 12px;
		color: var(--nv-accent-text);
		text-decoration: none;
	}

	.sm-tag-list {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	.sm-action-bar {
		container-type: inline-size;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px 14px;
		padding: 12px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.sm-selection-copy {
		font-size: 13px;
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}

	.sm-details {
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.sm-details-summary {
		padding: 12px 16px;
		font-size: 13px;
		font-weight: 500;
		color: var(--nv-text);
		cursor: pointer;
	}

	.sm-details-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 0 16px 14px;
	}

	.sm-reason-pills {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.sm-sample-list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 6px;
		max-height: 220px;
		overflow-y: auto;
	}

	.sm-sample-row {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 6px 12px;
		padding: 6px 10px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-rail);
	}

	.sm-mono {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12px;
		color: var(--nv-text);
		word-break: break-all;
	}

	.sm-job-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px 14px;
	}

	.sm-job-copy {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.sm-job-actions {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.sm-progress-block {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.sm-progress-meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 6px 12px;
	}

	.sm-progress {
		--sm-progress-radius: 999px;
		--sm-progress-indeterminate-size: 30%;
		--sm-progress-indeterminate-duration: 1.5s;
		container-type: inline-size;
		appearance: none;
		border: 0 solid;
		overflow: clip;
		width: 100%;
		height: 10px;
		border-radius: var(--sm-progress-radius);
		background: var(--nv-surface-2);
	}

	.sm-progress::-webkit-progress-bar {
		background: transparent;
	}

	.sm-progress::-webkit-progress-value {
		background: var(--nv-accent);
		border-radius: var(--sm-progress-radius);
		transition: inline-size var(--nv-dur-base) var(--nv-ease-out);
	}

	.sm-progress::-moz-progress-bar {
		background: var(--nv-accent);
		border-radius: var(--sm-progress-radius);
		transition: inline-size var(--nv-dur-base) var(--nv-ease-out);
	}

	.sm-progress:indeterminate::-webkit-progress-value {
		animation: sm-progress-slide var(--sm-progress-indeterminate-duration) infinite linear;
	}

	.sm-progress:indeterminate::-moz-progress-bar {
		animation: sm-progress-slide var(--sm-progress-indeterminate-duration) infinite linear;
	}

	@media (prefers-reduced-motion: reduce) {
		.sm-progress {
			--sm-progress-indeterminate-duration: 10s;
		}
	}

	@keyframes sm-progress-slide {
		from,
		to {
			inline-size: var(--sm-progress-indeterminate-size);
			margin-right: auto;
		}
		from {
			translate: -100%;
		}
		to {
			translate: 100cqi;
		}
	}

	.sm-current-key {
		margin: 0;
		font-size: 12px;
		color: var(--nv-text-3);
		word-break: break-all;
	}

	.sm-dialog-text {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text);
	}

	.sm-dialog-foot {
		container-type: inline-size;
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		width: 100%;
	}

	@container (max-width: 900px) {
		.sm-two-col {
			grid-template-columns: minmax(0, 1fr);
		}

		.sm-kpi-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.sm-job-kpis {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}
	}

	@container (max-width: 600px) {
		.sm-table,
		.sm-table thead,
		.sm-table tbody,
		.sm-table tr,
		.sm-table th,
		.sm-table td {
			display: block;
		}

		.sm-table thead {
			display: none;
		}

		.sm-table tbody tr {
			margin: 10px 12px;
			padding: 10px 12px;
			border-radius: var(--nv-r-md);
			border: 1px solid var(--nv-border);
			background: var(--nv-rail);
		}

		.sm-table tbody th,
		.sm-table tbody td {
			padding: 4px 0;
			border-bottom: 0;
			text-align: left;
			white-space: normal;
			background: transparent;
		}

		.sm-table tbody td {
			display: flex;
			align-items: baseline;
			justify-content: space-between;
			gap: 8px;
		}

		.sm-table tbody td::before {
			content: attr(data-label) ': ';
			font-size: 12px;
			font-weight: 500;
			color: var(--nv-text-2);
			flex-shrink: 0;
		}

		.sm-num {
			text-align: right;
		}

		.sm-table tbody td .sm-tag-list {
			justify-content: flex-end;
		}
	}

	@media (max-width: 768px) {
		.sm-secret-input {
			min-height: 44px;
			font-size: 16px;
		}

		.sm-secret-btn {
			width: 44px;
			height: 44px;
		}
	}

	@container (max-width: 440px) {
		.sm-header :global(.sm-config-btn) {
			width: 100%;
		}

		.sm-card-actions {
			flex-direction: column;
			align-items: stretch;
		}

		.sm-job-actions {
			width: 100%;
		}

		.sm-card-actions :global(.nv-btn),
		.sm-job-actions :global(.nv-btn),
		.sm-form-footer :global(.nv-btn),
		.sm-action-bar :global(.nv-btn) {
			width: 100%;
		}

		.sm-dialog-foot {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.sm-dialog-foot :global(.nv-btn) {
			width: 100%;
		}

		.sm-job-kpis {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}

	@container (max-width: 320px) {
		.sm-kpi-grid,
		.sm-job-kpis {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
