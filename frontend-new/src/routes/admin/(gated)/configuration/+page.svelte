<script lang="ts">
	import type { Component } from 'svelte';
	import {
		Box,
		CalendarRange,
		ChevronRight,
		Cloud,
		Cpu,
		CreditCard,
		Database,
		GitBranch,
		Globe,
		Hammer,
		KeyRound,
		LifeBuoy,
		Mail,
		Paperclip,
		Receipt,
		Server,
		ShieldCheck,
		SlidersHorizontal,
		Sparkles,
		Wallet,
		type LucideProps,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { fieldLabel, groupConfigSections, groupLabel, sectionHref, sectionLabel, sectionSlug, summarizeSection } from '$lib/admin/configuration';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import Search from '$lib/ds/inputs/Search.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';

	let { data } = $props();

	let query = $state('');

	const SECTION_ICONS: Record<string, Component<LucideProps>> = {
		attachments: Paperclip,
		storage: Database,
		smtp: Mail,
		auth_access: ShieldCheck,
		google: KeyRound,
		github: GitBranch,
		domains: Globe,
		hosting: Cloud,
		build_runner: Hammer,
		relay: Server,
		sandbox: Box,
		agent_loop: Cpu,
		playground: Sparkles,
		support_feature: LifeBuoy,
		payment: Wallet,
		xendit: CreditCard,
		doku: Receipt,
		billing: CalendarRange,
	};

	const sectionIcon = (name: string) => SECTION_ICONS[name] ?? SlidersHorizontal;

	const filtered = $derived.by(() => {
		const sections = data.configuration.ok ? data.configuration.data.sections : [];
		const q = query.trim().toLowerCase();
		if (!q) return sections;
		return sections.filter((section) => {
			const label = sectionLabel(section.name);
			const slug = sectionSlug(section.name);
			if (
				section.name.toLowerCase().includes(q) ||
				slug.includes(q) ||
				label.title.toLowerCase().includes(q) ||
				(label.description?.toLowerCase().includes(q) ?? false)
			) {
				return true;
			}
			return section.fields.some(
				(field) =>
					field.name.toLowerCase().includes(q) ||
					fieldLabel(section.name, field.name).toLowerCase().includes(q),
			);
		});
	});

	const groups = $derived(groupConfigSections(filtered));
</script>

<PageHeader title={m.admin_page_configuration()} intro={m.admin_config_intro()} />

{#if data.configuration.ok}
	{#if !data.configuration.data.can_manage}
		<Notice kind="info" text={m.admin_config_readonly()} />
	{/if}

	<div class="w-full sm:max-w-80">
		<Search label={m.admin_config_search()} placeholder={m.admin_config_search()} bind:value={query} />
	</div>

	{#if groups.length === 0}
		<EmptyState icon={SlidersHorizontal} title={m.admin_config_empty_search()} body={m.admin_config_empty_search_body()} />
	{:else}
		<div class="flex flex-col gap-8">
			{#each groups as group (group.key)}
				<section class="flex flex-col gap-3">
					<div class="flex items-baseline gap-2">
						<h2 class="text-ui font-medium text-text">{groupLabel(group.key)}</h2>
						<span class="font-mono text-label text-text-3 tabular-nums">{group.sections.length}</span>
					</div>
					<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
						{#each group.sections as section (section.name)}
							{@const label = sectionLabel(section.name)}
							{@const summary = summarizeSection(section)}
							<article class="cfg-card relative flex min-w-0 flex-col gap-3 rounded-md bg-bg p-4 outline -outline-offset-1 outline-border">
								<header class="flex items-start justify-between gap-3">
									<div class="flex min-w-0 flex-1 items-center gap-2.5">
										<span aria-hidden="true" class="inline-flex size-7 shrink-0 items-center justify-center rounded-sm bg-surface-2 text-text-2">
											<Icon icon={sectionIcon(section.name)} size={15} />
										</span>
										<h3 class="min-w-0 truncate text-ui font-medium text-text">
											<a href={sectionHref(section.name)} class="cfg-card-link">{label.title}</a>
										</h3>
									</div>
									<span aria-hidden="true" class="cfg-chev inline-flex shrink-0 pt-1 text-text-3">
										<Icon icon={ChevronRight} size={14} />
									</span>
								</header>
								{#if label.description}
									<p class="text-caption leading-normal text-text-2">{label.description}</p>
								{/if}
								<footer class="mt-auto flex items-center justify-between gap-2 border-t border-border pt-2.5">
									<Status
										small
										kind={summary.saved > 0 ? 'live' : summary.env > 0 ? 'ready' : 'idle'}
										label={summary.saved > 0
											? m.admin_config_status_saved({ count: String(summary.saved) })
											: summary.env > 0
												? m.admin_config_status_env({ count: String(summary.env) })
												: m.admin_config_status_unset()}
									/>
									<span class="font-mono text-label text-text-3 tabular-nums">
										{summary.configured}/{summary.total}
									</span>
								</footer>
							</article>
						{/each}
					</div>
				</section>
			{/each}
		</div>
	{/if}
{:else}
	<LoadFailed title={m.admin_config_failed()} problem={data.configuration.problem} />
{/if}

<style>
	.cfg-card {
		transition:
			background-color 140ms ease,
			outline-color 140ms ease;
	}

	.cfg-card:has(a.cfg-card-link:hover) {
		background: var(--nm-surface);
		outline-color: var(--nm-border-strong);
	}

	.cfg-card:has(a.cfg-card-link:focus-visible) {
		outline: 2px solid var(--nm-focus);
		outline-offset: 2px;
	}

	.cfg-card a.cfg-card-link {
		color: inherit;
		text-decoration: none;
	}

	.cfg-card a.cfg-card-link:focus-visible {
		outline: none;
	}

	.cfg-card a.cfg-card-link::after {
		content: '';
		position: absolute;
		inset: 0;
		border-radius: var(--nm-radius-md);
	}

	.cfg-chev {
		transition:
			transform 140ms ease,
			color 140ms ease;
	}

	.cfg-card:has(a.cfg-card-link:hover) .cfg-chev {
		transform: translateX(2px);
		color: var(--nm-text-2);
	}

	@media (prefers-reduced-motion: reduce) {
		.cfg-card,
		.cfg-chev {
			transition: none;
		}

		.cfg-card:has(a.cfg-card-link:hover) .cfg-chev {
			transform: none;
		}
	}
</style>
