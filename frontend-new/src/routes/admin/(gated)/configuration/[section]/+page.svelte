<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import type { HostingCheck, SandboxTestResult, SharedDevRelayStatus, ShipyardBuilderStatus } from '$lib/admin/api';
	import { groupConfigSections, groupLabel, sectionHref, sectionLabel, sectionSlug } from '$lib/admin/configuration';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import AppDatabasesPanel from '../AppDatabasesPanel.svelte';
	import AppOperationsPanel from '../AppOperationsPanel.svelte';
	import AuthAccessConfigSection from '../AuthAccessConfigSection.svelte';
	import BuildRunnerConfigSection from '../BuildRunnerConfigSection.svelte';
	import GenericConfigSection from '../GenericConfigSection.svelte';
	import HostingConfigSection from '../HostingConfigSection.svelte';
	import RelayConfigSection from '../RelayConfigSection.svelte';
	import SandboxConfigSection from '../SandboxConfigSection.svelte';
	import SupportFeatureConfigSection from '../SupportFeatureConfigSection.svelte';

	let { data, form } = $props();

	const headerLabel = $derived(sectionLabel(data.sectionName));
	const groupedSections = $derived(groupConfigSections(data.sections.map((name) => ({ name }))));
	const orderedSections = $derived(groupedSections.flatMap((group) => group.sections.map((item) => item.name)));

	let pillNav = $state<HTMLElement | null>(null);

	$effect(() => {
		const activeName = data.section?.name;
		if (!pillNav || !activeName) return;
		const activeLink = pillNav.querySelector<HTMLElement>('[aria-current="page"]');
		if (!activeLink) return;
		const target = activeLink.offsetLeft - pillNav.clientWidth / 2 + activeLink.clientWidth / 2;
		pillNav.scrollTo({ left: Math.max(0, target), behavior: 'auto' });
	});

	const mine = (action: string, section: string) =>
		form?.action === action && (form.ok ? (form.data as { section: string }).section === section : 'section' in form && form.section === section);

	const saveFeedback = (section: string) =>
		mine('save', section)
			? form?.ok
				? { ok: true as const }
				: { ok: false as const, detail: form && !form.ok ? form.problem?.message || undefined : undefined }
			: null;

	const partFeedback = (section: string, part: string) => {
		const saved = form?.action !== 'save' ? undefined : form.ok ? (form.data as { part?: string }).part : 'part' in form ? form.part : undefined;
		return saved === part ? saveFeedback(section) : null;
	};
	const databaseParts = [
		{ name: 'dev', title: m.admin_app_databases_dev(), description: m.admin_app_databases_dev_desc() },
		{ name: 'prod', title: m.admin_app_databases_prod(), description: m.admin_app_databases_prod_desc() },
	];

	const testFeedback = (section: string) => {
		if (!mine('test', section)) return null;
		if (form?.ok) {
			const result = form.data as { success: boolean; message: string; checks?: HostingCheck[] };
			return { ok: true as const, success: result.success, message: result.message, checks: result.checks };
		}
		return { ok: false as const, detail: form && !form.ok ? form.problem?.message || undefined : undefined };
	};

	const sandboxTestFeedback = () => {
		const feedback = testFeedback('sandbox');
		return feedback?.ok ? { ok: true as const, result: form?.data as SandboxTestResult } : feedback;
	};

	const provisionFeedback = (action: string, section: string) =>
		mine(action, section)
			? form?.ok
				? { ok: true as const }
				: { ok: false as const, detail: form && !form.ok ? form.problem?.message || undefined : undefined }
			: null;
</script>

<PageHeader
	title={headerLabel.title}
	intro={m.admin_config_section_intro()}
	meta={sectionSlug(data.sectionName)}
	back={{ href: '/admin/configuration', label: m.admin_config_back() }}
/>

{#if !data.configuration.ok}
	<LoadFailed title={m.admin_config_failed()} problem={data.configuration.problem} />
{:else if data.section}
	{#if !data.canManage}
		<Notice kind="info" text={m.admin_config_readonly()} />
	{/if}

	<div class="flex w-full min-w-0 flex-col gap-5 lg:flex-row lg:items-start lg:gap-6">
		<nav
			bind:this={pillNav}
			aria-label={m.admin_config_sections_nav()}
			class="flex w-full min-w-0 gap-1.5 overflow-x-auto pb-1 lg:hidden"
		>
			{#each orderedSections as name (name)}
				{@const itemLabel = sectionLabel(name)}
				{@const active = name === data.section.name}
				<a
					href={sectionHref(name)}
					aria-current={active ? 'page' : undefined}
					class={[
						'shrink-0 rounded-full px-3 py-1.5 text-caption whitespace-nowrap outline -outline-offset-1 pointer-coarse:min-h-11 pointer-coarse:py-3',
						active ? 'bg-surface-2 font-medium text-text outline-border-strong' : 'text-text-2 outline-border hover:text-text',
					]}
				>
					{itemLabel.title}
				</a>
			{/each}
		</nav>

		<nav aria-label={m.admin_config_sections_nav()} class="hidden w-55 shrink-0 flex-col gap-3.5 lg:flex">
			{#each groupedSections as group (group.key)}
				<div class="flex flex-col gap-0.5">
					<p class="px-2.5 pb-1 font-mono text-label tracking-label text-text-3 uppercase">{groupLabel(group.key)}</p>
					{#each group.sections as item (item.name)}
						{@const itemLabel = sectionLabel(item.name)}
						{@const active = item.name === data.section.name}
						<a
							href={sectionHref(item.name)}
							aria-current={active ? 'page' : undefined}
							class={[
								'flex items-center rounded-sm px-2.5 py-1.5 text-ui outline-offset-1',
								active ? 'bg-surface-2 font-medium text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text',
							]}
						>
							<span class="truncate">{itemLabel.title}</span>
						</a>
					{/each}
				</div>
			{/each}
		</nav>

		<div class="flex min-w-0 flex-1 flex-col gap-6">
			{#key data.section.name}
				{#if data.section.name === 'sandbox'}
					<SandboxConfigSection
						section={data.section}
						canManage={data.canManage}
						feedback={saveFeedback(data.section.name)}
						testFeedback={sandboxTestFeedback()}
					/>
				{:else if data.section.name === 'relay'}
					<RelayConfigSection
						section={data.section}
						canManage={data.canManage}
						sharedDevRelay={mine('provisionRelayDev', data.section.name) && form?.ok && 'status' in form.data
							? (form.data as { status: SharedDevRelayStatus }).status
							: data.sharedDevRelay}
						feedback={saveFeedback(data.section.name)}
						provisionFeedback={provisionFeedback('provisionRelayDev', data.section.name)}
					/>
				{:else if data.section.name === 'support_feature'}
					<SupportFeatureConfigSection
						section={data.section}
						canManage={data.canManage}
						feedback={saveFeedback(data.section.name)}
					/>
				{:else if data.section.name === 'auth_access'}
					<AuthAccessConfigSection
						section={data.section}
						canManage={data.canManage}
						feedback={saveFeedback(data.section.name)}
					/>
				{:else if data.section.name === 'build_runner'}
					<BuildRunnerConfigSection
						section={data.section}
						canManage={data.canManage}
						shipyardBuilder={mine('provisionShipyardBuilder', data.section.name) && form?.ok && 'status' in form.data
							? (form.data as { status: ShipyardBuilderStatus }).status
							: data.shipyardBuilder}
						feedback={saveFeedback(data.section.name)}
						provisionFeedback={provisionFeedback('provisionShipyardBuilder', data.section.name)}
					/>
				{:else if data.section.name === 'hosting'}
					<HostingConfigSection
						section={data.section}
						canManage={data.canManage}
						feedback={saveFeedback(data.section.name)}
						testFeedback={testFeedback(data.section.name)}
					/>
					{#if data.appOperations}
						<AppOperationsPanel operations={data.appOperations} canManage={data.canManage} {form} />
					{/if}
				{:else if data.section.name === 'sumopod'}
					{#each databaseParts as part (part.name)}
						<GenericConfigSection
							section={{ ...data.section, fields: data.section.fields.filter((field) => field.name.startsWith(`${part.name}_`)) }}
							{part}
							canManage={data.canManage}
							feedback={partFeedback(data.section.name, part.name)}
							testFeedback={null}
						/>
					{/each}
					{#if data.appDatabases}
						<AppDatabasesPanel
							databases={data.appDatabases}
							projects={data.databaseProjects ?? null}
							canManage={data.canManage}
							{form}
						/>
					{/if}
				{:else}
					<GenericConfigSection
						section={data.section}
						canManage={data.canManage}
						feedback={saveFeedback(data.section.name)}
						testFeedback={testFeedback(data.section.name)}
					/>
				{/if}
			{/key}
		</div>
	</div>
{/if}
