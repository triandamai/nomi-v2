<script lang="ts">
	import { Check } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import { full, localParts, slugify } from '$lib/admin/format';
	import type { AdminModel } from '$lib/admin/api';
	import { CARD_TONES, PICTURE_MODELS, PLAN_JOBS, SANDBOX_SIZES, type PlanJob } from '$lib/admin/plans';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import Select from '$lib/ds/admin/Select.svelte';
	import TextArea from '$lib/ds/admin/TextArea.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Toggle from '$lib/ds/inputs/Toggle.svelte';
	import Checkbox from '$lib/ds/inputs/Checkbox.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	let { data, form } = $props();

	const NEW_PLAN_PICTURES = 10;
	const language = getLocale();
	const canWrite = $derived(can(data.access, 'plans', 'write'));
	const existing = $derived(data.plan?.ok ? data.plan.data : null);

	const initial = () => (data.plan?.ok ? data.plan.data : null);
	let name = $state(initial()?.name ?? '');
	let slug = $state(initial()?.slug ?? '');
	let slugTyped = $state(Boolean(initial()));
	let priceLabel = $state(initial()?.price_label ?? '');
	let promoLabel = $state(initial()?.promo_label ?? '');
	let promoPriceLabel = $state(initial()?.promo_price_label ?? '');
	let featuresText = $state(initial()?.features.join('\n') ?? '');
	let active = $state(initial()?.is_active ?? true);
	let maxProjects = $state(initial()?.max_projects !== null && initial()?.max_projects !== undefined ? String(initial()?.max_projects) : '');
	let maxStorageMb = $state(initial()?.max_storage_mb !== null && initial()?.max_storage_mb !== undefined ? String(initial()?.max_storage_mb) : '');
	let maxOrgs = $state(initial()?.max_orgs !== null && initial()?.max_orgs !== undefined ? String(initial()?.max_orgs) : '');
	let maxOrgMembers = $state(initial()?.max_org_members !== null && initial()?.max_org_members !== undefined ? String(initial()?.max_org_members) : '');
	let maxCustomCrew = $state(initial()?.max_custom_crew !== null && initial()?.max_custom_crew !== undefined ? String(initial()?.max_custom_crew) : '');
	let customDomain = $state(initial()?.custom_domain ?? true);
	let sandboxSize = $state(initial()?.sandbox_size ?? '');
	let allModels = $state(initial()?.all_models ?? true);
	let modelIds = $state<string[]>([...(initial()?.model_ids ?? [])]);
	let deleting = $state(false);
	let deleteForm: HTMLFormElement | undefined = $state();

	const tones = CARD_TONES.map((tone) => ({ value: tone, label: tone }));
	const sandboxOptions = [
		{ value: '', label: m.admin_plan_sandbox_default() },
		...SANDBOX_SIZES.map((size) => ({ value: size, label: size })),
	];
	const previewFeatures = $derived(
		featuresText
			.split('\n')
			.map((line) => line.trim())
			.filter(Boolean)
			.slice(0, 3),
	);
	const everyones = (is: (model: AdminModel) => boolean) => data.models.find((model) => model.enabled && is(model))?.label;
	const jobs = $derived<Record<PlanJob, { label: string; usual: string }>>({
		chat: { label: m.admin_models_default(), usual: everyones((model) => model.is_default) ?? m.admin_plan_job_from_models() },
		files: { label: m.admin_models_files(), usual: everyones((model) => model.is_files_model) ?? m.admin_plan_job_from_models() },
		coding: { label: m.admin_models_coding(), usual: everyones((model) => model.is_coding_model) ?? m.admin_plan_job_chat_model() },
		design: { label: m.admin_models_design(), usual: everyones((model) => model.is_design_model) ?? m.admin_plan_job_chat_model() },
		design_pictures: { label: m.admin_models_design_pictures(), usual: everyones((model) => model.is_design_pictures_model) ?? m.admin_plan_job_files_model() },
		make_pictures: { label: m.admin_plan_job_make_pictures(), usual: m.admin_plan_job_from_tools() },
	});
	function jobOptions(job: PlanJob) {
		const saved = existing?.models?.[job];
		const offered: { value: string; label: string }[] =
			job === 'make_pictures'
				? [...PICTURE_MODELS]
				: data.models
						.filter((model) => model.enabled || model.id === saved)
						.map((model) => ({ value: model.id, label: model.enabled ? model.label : `${model.label} (${m.admin_model_off()})` }));
		if (saved && !offered.some((one) => one.value === saved)) offered.push({ value: saved, label: m.admin_plan_job_saved() });
		return [{ value: '', label: m.admin_plan_job_usual({ model: jobs[job].usual }) }, ...offered];
	}
	const formatStorage = (mb: string) => {
		const n = Number(mb.replace(/[\s,._]/g, ''));
		if (!mb.trim() || !Number.isFinite(n) || n < 0) return m.admin_plan_unlimited();
		return n >= 1024 && n % 1024 === 0 ? `${n / 1024} GB` : `${n} MB`;
	};
</script>

{#snippet save()}<Button label={existing ? m.admin_save() : m.admin_plan_create()} variant="inverse" type="submit" />{/snippet}

{#if data.plan && !data.plan.ok}
	<PageHeader title={m.admin_page_plans()} back={{ href: '/admin/plans', label: m.admin_plan_back() }} />
	<LoadFailed title={m.admin_plan_failed()} problem={data.plan.problem} />
{:else}
	<PageHeader
		title={existing?.name ?? m.admin_plan_new()}
		meta={existing ? m.admin_plan_meta({ slug: existing.slug, count: full(existing.subscribers, language) }) : undefined}
		back={{ href: '/admin/plans', label: m.admin_plan_back() }}
	/>

	<form method="POST" action="?/save" use:enhance={() => ({ update }) => update({ reset: false })} class="flex flex-col gap-6">
		<FormSection title={m.admin_plan_details()} description={m.admin_plan_details_desc()}>
			<div class="grid gap-4 sm:grid-cols-2">
				<TextField
					label={m.admin_plan_name()}
					name="name"
					bind:value={name}
					required
					disabled={!canWrite}
					autocomplete="off"
					oninput={(value) => {
						if (!slugTyped) slug = slugify(value);
					}}
				/>
				<TextField label={m.admin_plan_slug()} name="slug" bind:value={slug} helper={m.admin_plan_slug_helper()} mono required disabled={!canWrite} autocomplete="off" oninput={() => (slugTyped = true)} />
				<TextField label={m.admin_plan_tokens()} name="monthly_tokens" value={existing ? String(existing.monthly_tokens) : ''} helper={m.admin_plan_tokens_helper()} mono required disabled={!canWrite} autocomplete="off" />
				<TextField label={m.admin_plan_pictures()} name="monthly_pictures" value={String(existing?.monthly_pictures ?? NEW_PLAN_PICTURES)} helper={m.admin_plan_pictures_helper()} mono required disabled={!canWrite} autocomplete="off" />
				<TextField label={m.admin_plan_price()} name="price_label" bind:value={priceLabel} helper={m.admin_plan_price_helper()} disabled={!canWrite} autocomplete="off" />
				<TextField
					label={m.admin_plan_price_idr()}
					name="price_idr"
					value={existing?.price_idr ? String(existing.price_idr) : ''}
					placeholder="99000"
					helper={m.admin_plan_price_idr_helper()}
					mono
					disabled={!canWrite}
					autocomplete="off"
				/>
				<div class="sm:col-span-2"><TextArea label={m.admin_plan_description()} name="description" value={existing?.description ?? ''} disabled={!canWrite} /></div>
				<div class="sm:col-span-2"><TextArea label={m.admin_plan_features()} name="features" bind:value={featuresText} helper={m.admin_plan_features_helper()} disabled={!canWrite} /></div>
				<Select label={m.admin_plan_tone()} name="card_tone" value={existing?.card_tone ?? 'glow'} options={tones} mono disabled={!canWrite} />
				<TextField label={m.admin_plan_order()} name="sort_order" value={String(existing?.sort_order ?? 0)} helper={m.admin_plan_order_helper()} mono disabled={!canWrite} autocomplete="off" />
				<div class="flex flex-col gap-1 sm:col-span-2">
					<Toggle label={m.admin_plan_active()} bind:checked={active} disabled={!canWrite || Boolean(existing?.is_default)} />
					<p class="text-caption text-text-3">{existing?.is_default ? m.admin_plan_default_always_on() : m.admin_plan_active_helper()}</p>
					<input type="hidden" name="is_active" value={existing?.is_default || active ? 'on' : ''} />
				</div>
			</div>
		</FormSection>

		<FormSection title={m.admin_plan_limits_section()} description={m.admin_plan_limits_desc()}>
			<div class="grid gap-4 sm:grid-cols-2">
				<TextField label={m.admin_plan_max_projects()} name="max_projects" bind:value={maxProjects} placeholder="15" helper={m.admin_plan_max_projects_helper()} mono disabled={!canWrite} autocomplete="off" />
				<TextField label={m.admin_plan_max_storage_mb()} name="max_storage_mb" bind:value={maxStorageMb} placeholder="2048" helper={m.admin_plan_max_storage_mb_helper()} mono disabled={!canWrite} autocomplete="off" />
				<Select label={m.admin_plan_sandbox_size()} name="sandbox_size" bind:value={sandboxSize} options={sandboxOptions} helper={m.admin_plan_sandbox_size_helper()} mono disabled={!canWrite} />
				<TextField label={m.admin_plan_max_orgs()} name="max_orgs" bind:value={maxOrgs} placeholder={m.admin_plan_unlimited()} mono disabled={!canWrite} autocomplete="off" />
				<TextField label={m.admin_plan_max_org_members()} name="max_org_members" bind:value={maxOrgMembers} placeholder={m.admin_plan_unlimited()} mono disabled={!canWrite} autocomplete="off" />
				<TextField label={m.admin_plan_max_custom_crew()} name="max_custom_crew" bind:value={maxCustomCrew} placeholder={m.admin_plan_unlimited()} mono disabled={!canWrite} autocomplete="off" />
				<div class="flex flex-col gap-1 sm:col-span-2">
					<Toggle label={m.admin_plan_custom_domain()} bind:checked={customDomain} disabled={!canWrite} />
					<p class="text-caption text-text-3">{m.admin_plan_custom_domain_helper()}</p>
					<input type="hidden" name="custom_domain" value={customDomain ? 'on' : ''} />
				</div>
			</div>
		</FormSection>

		<FormSection title={m.admin_plan_jobs_section()} description={m.admin_plan_jobs_desc()}>
			<div class="grid gap-4 sm:grid-cols-2">
				{#each PLAN_JOBS as job (job)}
					<Select label={jobs[job].label} name="job_{job}" value={existing?.models?.[job] ?? ''} options={jobOptions(job)} disabled={!canWrite} />
				{/each}
			</div>
		</FormSection>

		<FormSection title={m.admin_plan_models_section()} description={m.admin_plan_models_desc()}>
			<div class="flex flex-col gap-4">
				<div class="flex flex-col gap-1">
					<Toggle label={m.admin_plan_all_models()} bind:checked={allModels} disabled={!canWrite} />
					<p class="text-caption text-text-3">{m.admin_plan_all_models_helper()}</p>
					<input type="hidden" name="all_models" value={allModels ? 'on' : ''} />
				</div>
				{#if !allModels}
					<fieldset class="flex flex-col gap-2">
						<legend class="mb-2 text-ui font-medium text-text">{m.admin_plan_models_pick()}</legend>
						{#if data.models.length === 0}
							<p class="text-caption text-text-3">{m.admin_plan_models_none()}</p>
						{:else}
							<div class="flex flex-wrap gap-x-6 gap-y-2">
								{#each data.models as model (model.id)}
									<Checkbox
										label={model.enabled ? `${model.label} · ${model.provider}` : `${model.label} · ${model.provider} (${m.admin_model_off()})`}
										checked={modelIds.includes(model.id)}
										disabled={!canWrite}
										onchange={(on) => (modelIds = on ? [...modelIds, model.id] : modelIds.filter((id) => id !== model.id))}
									/>
								{/each}
							</div>
						{/if}
						{#each modelIds as id (id)}<input type="hidden" name="model_ids" value={id} />{/each}
					</fieldset>
				{/if}
				<p class="text-caption text-text-3">{m.admin_plan_models_own_key()}</p>
			</div>
		</FormSection>

		<FormSection title={m.admin_plan_promo_section()} description={m.admin_plan_promo_desc()} footer={canWrite ? save : undefined}>
			<div class="grid gap-4 sm:grid-cols-2">
				<TextField label={m.admin_plan_promo_label()} name="promo_label" bind:value={promoLabel} disabled={!canWrite} autocomplete="off" />
				<TextField label={m.admin_plan_promo_price()} name="promo_price_label" bind:value={promoPriceLabel} disabled={!canWrite} autocomplete="off" />
				<TextField
					label={m.admin_plan_promo_price_idr()}
					name="promo_price_idr"
					value={existing?.promo_price_idr !== null && existing?.promo_price_idr !== undefined ? String(existing.promo_price_idr) : ''}
					placeholder="49000"
					helper={m.admin_plan_promo_price_idr_helper()}
					mono
					disabled={!canWrite}
					autocomplete="off"
				/>
				<TextField label={m.admin_plan_promo_ends()} name="promo_ends_at" value={localParts(existing?.promo_ends_at, 'UTC').date} placeholder="2026-12-31" mono disabled={!canWrite} autocomplete="off" />
			</div>
			<Outcome {form} action="save" done={m.admin_plan_saved()} failed={m.admin_plan_save_failed()} />
		</FormSection>

		<FormSection title={m.admin_plan_preview_section()} description={m.admin_plan_preview_desc()}>
			<div class="rounded-lg border border-border bg-surface p-4">
				<div class="flex flex-wrap items-baseline justify-between gap-2">
					<div class="flex flex-wrap items-center gap-2">
						<span class="text-ui font-semibold text-text">{name || m.admin_plan_new()}</span>
						{#if existing?.is_default}
							<Tag kind="neutral" label={m.plan_current()} />
						{:else if promoLabel.trim()}
							<Tag kind="go" label={promoLabel.trim()} />
						{/if}
					</div>
					<div class="flex items-baseline gap-2 font-mono">
						<span class="text-heading font-semibold text-text">{promoPriceLabel.trim() || priceLabel.trim() || '—'}</span>
						{#if promoPriceLabel.trim() && priceLabel.trim()}
							<s class="text-caption text-text-3">{priceLabel.trim()}</s>
						{/if}
					</div>
				</div>
				{#if previewFeatures.length > 0}
					<ul class="mt-3 flex flex-col gap-1.5 text-caption text-text-2">
						{#each previewFeatures as feature (feature)}
							<li class="flex items-center gap-2"><span class="inline-flex shrink-0 text-text-3"><Icon icon={Check} size={14} /></span><span>{feature}</span></li>
						{/each}
					</ul>
				{/if}
				<div class="mt-3 flex flex-wrap gap-1.5 border-t border-border pt-3">
					<Tag kind="neutral" label="{m.admin_plan_max_projects()}: {maxProjects.trim() || m.admin_plan_unlimited()}" />
					<Tag kind="neutral" label="{m.admin_plan_max_storage_mb()}: {formatStorage(maxStorageMb)}" />
					<Tag kind="neutral" label="{m.admin_plan_sandbox_size()}: {sandboxSize || m.admin_plan_sandbox_default()}" />
					<Tag kind={customDomain ? 'go' : 'neutral'} label="{m.admin_plan_custom_domain()}: {customDomain ? '✓' : '✗'}" />
				</div>
			</div>
		</FormSection>
	</form>

	{#if existing && canWrite}
		{#snippet remove()}<Button label={m.admin_plan_delete()} variant="danger" onclick={() => (deleting = true)} />{/snippet}
		<FormSection title={m.admin_plan_delete_section()} description={m.admin_plan_delete_desc()} footer={remove} danger>
			<Outcome {form} action="delete" failed={m.admin_plan_delete_failed()} />
		</FormSection>
		<form bind:this={deleteForm} method="POST" action="?/delete" use:enhance hidden></form>
		<ConfirmDialog
			bind:open={deleting}
			title={m.admin_plan_delete_title({ name: existing.name })}
			body={m.admin_plan_delete_body()}
			confirmLabel={m.admin_plan_delete()}
			cancelLabel={m.admin_cancel()}
			onconfirm={() => {
				deleting = false;
				deleteForm?.requestSubmit();
			}}
		/>
	{/if}
{/if}
