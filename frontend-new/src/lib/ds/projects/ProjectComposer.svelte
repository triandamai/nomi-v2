<script lang="ts">
	import Segmented from '../inputs/Segmented.svelte';
	import { ArrowRight, ArrowUp, ChevronDown, ChevronUp, Database, GitBranch, Globe, LayoutDashboard, NotebookText, RectangleHorizontal, Search, Timer } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { ProjectSeoInput } from '$lib/adapters/api';
	import Icon from '../foundations/Icon.svelte';
	import GithubMark from '../foundations/GithubMark.svelte';
	import Mascot from '../agents/Mascot.svelte';
	import Button from '../actions/Button.svelte';
	import PhonePill from '../actions/PhonePill.svelte';
	import ProjectSeoEditor from '$lib/projects/ProjectSeoEditor.svelte';

	type Props = {
		value?: string;
		domain: string;
		database?: string;
		onbuild: (description: string, seo?: ProjectSeoInput, bannerFile?: File | null, includeAdmin?: boolean) => void;
		onimport?: () => void;
		phone?: boolean;
		kind?: 'web' | 'presentation' | 'video';
	};
	let { value = $bindable(''), domain, database, onbuild, onimport, phone = false, kind = $bindable('web') }: Props = $props();

	let seoOpen = $state(false);
	let includeAdmin = $state(false);
	let seoTitle = $state('');
	let seoDescription = $state('');
	let seoOgTitle = $state('');
	let seoOgDescription = $state('');
	let seoOgImageUrl = $state('');
	let seoTwitterCard = $state<'summary_large_image' | 'summary'>('summary_large_image');
	let seoBannerFile = $state<File | null>(null);

	const hasSeo = $derived(
		Boolean(
			seoTitle.trim() ||
				seoDescription.trim() ||
				seoOgTitle.trim() ||
				seoOgDescription.trim() ||
				seoOgImageUrl.trim() ||
				seoBannerFile,
		),
	);
	const hasSetup = $derived(hasSeo || includeAdmin);
	const setupChipLabel = $derived(
		hasSeo && includeAdmin
			? m.projects_seo_admin_chip_ready()
			: includeAdmin
				? m.projects_admin_scaffold_chip()
				: hasSeo
					? m.seo_composer_configured()
					: m.seo_composer_chip(),
	);

	const kinds = $derived([
		{ value: 'web', label: m.project_kind_web() },
		{ value: 'presentation', label: m.project_kind_presentation() },
		{ value: 'video', label: m.project_kind_video() },
	]);
	const pick = (next: string) => (kind = next === 'presentation' || next === 'video' ? next : 'web');
	const placeholder = $derived(kind === 'presentation' ? m.projects_composer_deck() : kind === 'video' ? m.projects_composer_video() : m.projects_composer_placeholder());
	const create = $derived(kind === 'presentation' ? m.projects_make_deck() : kind === 'video' ? m.projects_make_video() : m.projects_start_building());
	const made = $derived(kind === 'presentation' ? [{ icon: RectangleHorizontal, label: '16:9' }, { icon: NotebookText, label: m.projects_provision_notes() }] : kind === 'video' ? [{ icon: RectangleHorizontal, label: '16:9' }, { icon: Timer, label: m.projects_provision_length() }] : []);

	let field: HTMLTextAreaElement | undefined = $state();

	function build(event?: SubmitEvent) {
		event?.preventDefault();
		const description = value.trim();
		if (!description) return field?.focus();
		if (kind === 'web' && (hasSeo || includeAdmin)) {
			const seo: ProjectSeoInput | undefined = hasSeo
				? {
						title: seoTitle.trim() || undefined,
						description: seoDescription.trim() || undefined,
						og_title: seoOgTitle.trim() || undefined,
						og_description: seoOgDescription.trim() || undefined,
						og_image_url: seoOgImageUrl.trim() || undefined,
						twitter_card: seoTwitterCard,
					}
				: undefined;
			onbuild(description, seo, seoBannerFile, includeAdmin || undefined);
			return;
		}
		onbuild(description);
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key !== 'Enter' || event.shiftKey || event.isComposing) return;
		event.preventDefault();
		build();
	}

	function grow(element: HTMLTextAreaElement) {
		const fit = () => {
			element.style.height = 'auto';
			element.style.height = `${Math.min(element.scrollHeight, 95)}px`;
		};
		$effect(() => {
			void value;
			fit();
		});
		let alive = true;
		document.fonts?.ready.then(() => {
			if (alive) fit();
		});
		return {
			destroy() {
				alive = false;
			},
		};
	}
</script>

{#if phone}
	<form aria-label={m.projects_composer_label()} onsubmit={build} class="flex w-full flex-col gap-3.5">
		<Segmented label={m.project_kind_label()} options={kinds} value={kind} onchange={pick} />
		<div class={['flex flex-col gap-3 rounded-xl bg-bg p-3.5 outline -outline-offset-1 focus-within:outline-focus', value ? 'outline-focus' : 'outline-border-strong']}>
			<textarea
				bind:this={field}
				bind:value
				use:grow
				{onkeydown}
				rows="2"
				aria-label={m.projects_composer_label()}
				{placeholder}
				class="min-w-0 resize-none bg-transparent text-phone text-text caret-accent outline-none placeholder:text-text-3"
			></textarea>
			<ul aria-label={m.projects_provisions()} class="flex flex-wrap gap-1.5">
				{#each made as chip (chip.label)}
					<li class="inline-flex h-7 items-center gap-1.25 rounded-full border border-border-strong px-2.25">
						<span class="inline-flex text-text-3"><Icon icon={chip.icon} size={13} /></span>
						<span class="font-mono text-label text-text-3">{chip.label}</span>
					</li>
				{/each}
				{#if kind === 'web'}
				<li class="inline-flex h-7 items-center gap-1.25 rounded-full border border-border-strong px-2.25">
					<span class="inline-flex text-text-3"><Icon icon={GitBranch} size={13} /></span>
					<span class="font-mono text-label text-text-3">{m.projects_provision_repo()}</span>
				</li>
				{#if domain}
					<li class="inline-flex h-7 items-center gap-1.25 rounded-full border border-border-strong px-2.25">
						<span class="inline-flex text-text-3"><Icon icon={Globe} size={13} /></span>
						<span class="font-mono text-label text-text-3">*.{domain}</span>
					</li>
				{/if}
				<li class={['inline-flex h-7 items-center gap-1.25 rounded-full border px-2.25', database ? 'border-accent bg-accent-bg' : 'border-border-strong']}>
					<span class={['inline-flex', database ? 'text-accent' : 'text-text-3']}><Icon icon={Database} size={13} /></span>
					<span class={['font-mono text-label', database ? 'text-accent' : 'text-text-3']}>{m.projects_provision_database({ note: database ?? m.projects_provision_optional() })}</span>
				</li>
				<li>
					<button
						type="button"
						aria-expanded={seoOpen}
						onclick={() => (seoOpen = !seoOpen)}
						class={['inline-flex h-7 cursor-pointer items-center gap-1.25 rounded-full border px-2.25', seoOpen || hasSetup ? 'border-accent bg-accent-bg text-accent' : 'border-border-strong text-text-3']}
					>
						<span class="inline-flex"><Icon icon={Search} size={13} /></span>
						<span class="font-mono text-label">{setupChipLabel}</span>
						<span class="inline-flex"><Icon icon={seoOpen ? ChevronUp : ChevronDown} size={12} /></span>
					</button>
				</li>
				{/if}
			</ul>
			{#if kind === 'web' && seoOpen}
				<div class="flex flex-col gap-3 border-t border-border pt-3">
					<button
						type="button"
						role="switch"
						aria-checked={includeAdmin}
						onclick={() => (includeAdmin = !includeAdmin)}
						class={[
							'flex w-full cursor-pointer items-start justify-between gap-3 rounded-lg border px-3 py-2.5 text-left',
							includeAdmin ? 'border-accent bg-accent-bg' : 'border-border bg-surface',
						]}
					>
						<span class="flex min-w-0 items-start gap-2.5">
							<span class={['mt-0.5 inline-flex shrink-0', includeAdmin ? 'text-accent' : 'text-text-3']}>
								<Icon icon={LayoutDashboard} size={15} />
							</span>
							<span class="flex min-w-0 flex-col gap-0.5">
								<span class="text-ui font-medium text-text">{m.projects_admin_scaffold_toggle()}</span>
								<span class="text-label text-text-2">{m.projects_admin_scaffold_hint()}</span>
							</span>
						</span>
						<span
							aria-hidden="true"
							class={[
								'mt-0.5 inline-flex h-5 w-9 shrink-0 items-center rounded-full p-0.5',
								includeAdmin ? 'justify-end bg-accent' : 'justify-start bg-border-strong',
							]}
						>
							<span class="size-4 rounded-full bg-bg"></span>
						</span>
					</button>
					<div class="border-t border-border pt-3">
						<ProjectSeoEditor
							bind:title={seoTitle}
							bind:description={seoDescription}
							bind:ogTitle={seoOgTitle}
							bind:ogDescription={seoOgDescription}
							bind:ogImageUrl={seoOgImageUrl}
							bind:twitterCard={seoTwitterCard}
							fallbackDescription={value}
							previewHost={domain ? `your-app.${domain}` : 'your-app.nomi.app'}
							compact
							onuploadbanner={(file) => (seoBannerFile = file)}
							onremovebanner={() => (seoBannerFile = null)}
						/>
					</div>
				</div>
			{/if}
		</div>
		<div class="flex items-center gap-2.5">
			{#if onimport && kind === 'web'}
				<button type="button" onclick={onimport} class="inline-flex h-11 cursor-pointer items-center gap-1.5 px-1 text-body text-text-2 outline-offset-2">
					<span class="inline-flex"><Icon icon={GithubMark} size={16} /></span>{m.projects_import_github()}
				</button>
			{/if}
			<span class="flex-1"></span>
			<PhonePill type="submit" variant="inverse" label={create} icon={ArrowUp} />
		</div>
	</form>
{:else}
<form
	aria-label={m.projects_composer_label()}
	onsubmit={build}
	class={[
		'flex w-196 max-w-full flex-col rounded-md bg-surface outline -outline-offset-1 focus-within:outline-accent',
		value ? 'outline-accent' : 'outline-border-strong',
	]}
>
	<div class="flex items-center gap-3 px-4 py-3.5">
		<Mascot agent={kind === 'web' ? 'koda' : 'sora'} size={20} live />
		<textarea
			bind:this={field}
			bind:value
			use:grow
			{onkeydown}
			rows="1"
			aria-label={m.projects_composer_label()}
			{placeholder}
			class="min-w-0 flex-1 resize-none bg-transparent text-body text-text caret-accent outline-none placeholder:text-text-3"
		></textarea>
		<Segmented label={m.project_kind_label()} options={kinds} value={kind} onchange={pick} />
	</div>
	<div class="flex items-center gap-2 border-t border-border pt-2.25 pr-3 pb-2.5 pl-4">
		<ul aria-label={m.projects_provisions()} class="flex min-w-0 items-center gap-1.5">
			{#each made as chip (chip.label)}
				<li class="inline-flex h-6 shrink-0 items-center gap-1.5 rounded-sm bg-surface-2 px-2">
					<span class="inline-flex text-text-3"><Icon icon={chip.icon} size={12} /></span>
					<span class="font-mono text-label text-text-2">{chip.label}</span>
				</li>
			{/each}
			{#if kind === 'web'}
			<li class="inline-flex h-6 shrink-0 items-center gap-1.5 rounded-sm bg-surface-2 px-2">
				<span class="inline-flex text-text-3"><Icon icon={GitBranch} size={12} /></span>
				<span class="font-mono text-label text-text-2">{m.projects_provision_repo()}</span>
			</li>
			{#if domain}
				<li class="inline-flex h-6 shrink-0 items-center gap-1.5 rounded-sm bg-surface-2 px-2">
					<span class="inline-flex text-text-3"><Icon icon={Globe} size={12} /></span>
					<span class="font-mono text-label text-text-2">*.{domain}</span>
				</li>
			{/if}
			<li class={['inline-flex h-6 shrink-0 items-center gap-1.5 rounded-sm bg-surface-2 px-2', database && 'outline -outline-offset-1 outline-accent']}>
				<span class={['inline-flex', database ? 'text-accent' : 'text-text-3']}><Icon icon={Database} size={12} /></span>
				<span class={['font-mono text-label', database ? 'text-text' : 'text-text-2']}>{m.projects_provision_database({ note: database ?? m.projects_provision_optional() })}</span>
			</li>
			<li>
				<button
					type="button"
					aria-expanded={seoOpen}
					onclick={() => (seoOpen = !seoOpen)}
					class={[
						'inline-flex h-6 shrink-0 cursor-pointer items-center gap-1.5 rounded-sm bg-surface-2 px-2 hover:text-text',
						seoOpen || hasSetup ? 'outline -outline-offset-1 outline-accent text-text' : 'text-text-2',
					]}
				>
					<span class={['inline-flex', seoOpen || hasSetup ? 'text-accent' : 'text-text-3']}><Icon icon={Search} size={12} /></span>
					<span class="font-mono text-label">{setupChipLabel}</span>
					<span class="inline-flex text-text-3"><Icon icon={seoOpen ? ChevronUp : ChevronDown} size={12} /></span>
				</button>
			</li>
			{/if}
		</ul>
		<span class="ml-auto flex shrink-0 items-center gap-2">
			{#if onimport && kind === 'web'}
				<button
					type="button"
					onclick={onimport}
					class="inline-flex h-7.5 cursor-pointer items-center gap-1.5 rounded-sm px-2.5 text-ui whitespace-nowrap text-text-2 outline-offset-0 hover:bg-surface-2 hover:text-text focus-visible:outline-3 pointer-coarse:min-h-11"
				>
					<span class="inline-flex text-text-3"><Icon icon={GithubMark} size={14} /></span>
					{m.projects_import_github()}
				</button>
			{/if}
			<Button type="submit" label={create} iconEnd={ArrowRight} />
		</span>
	</div>
	{#if kind === 'web' && seoOpen}
		<div class="flex flex-col gap-3 border-t border-border px-4 py-3.5">
			<button
				type="button"
				role="switch"
				aria-checked={includeAdmin}
				onclick={() => (includeAdmin = !includeAdmin)}
				class={[
					'flex w-full cursor-pointer items-center justify-between gap-3 rounded-md border px-3 py-2.5 text-left',
					includeAdmin ? 'border-accent bg-accent-bg' : 'border-border bg-surface-2',
				]}
			>
				<span class="flex min-w-0 items-center gap-2.5">
					<span class={['inline-flex shrink-0', includeAdmin ? 'text-accent' : 'text-text-3']}>
						<Icon icon={LayoutDashboard} size={15} />
					</span>
					<span class="flex min-w-0 flex-col gap-0.5">
						<span class="text-ui font-medium text-text">{m.projects_admin_scaffold_toggle()}</span>
						<span class="text-label text-text-2">{m.projects_admin_scaffold_hint()}</span>
					</span>
				</span>
				<span
					aria-hidden="true"
					class={[
						'inline-flex h-5 w-9 shrink-0 items-center rounded-full p-0.5',
						includeAdmin ? 'justify-end bg-accent' : 'justify-start bg-border-strong',
					]}
				>
					<span class="size-4 rounded-full bg-bg"></span>
				</span>
			</button>
			<div class="border-t border-border pt-3">
				<ProjectSeoEditor
					bind:title={seoTitle}
					bind:description={seoDescription}
					bind:ogTitle={seoOgTitle}
					bind:ogDescription={seoOgDescription}
					bind:ogImageUrl={seoOgImageUrl}
					bind:twitterCard={seoTwitterCard}
					fallbackDescription={value}
					previewHost={domain ? `your-app.${domain}` : 'your-app.nomi.app'}
					compact
					onuploadbanner={(file) => (seoBannerFile = file)}
					onremovebanner={() => (seoBannerFile = null)}
				/>
			</div>
		</div>
	{/if}
</form>
{/if}
