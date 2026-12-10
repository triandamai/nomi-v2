<script lang="ts">
	import { untrack } from 'svelte';
	import { Check, ChevronDown, FileText, Play, Presentation } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import ChatView from '$lib/chat/ChatView.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Menu from '$lib/ds/overlays/Menu.svelte';
	import StudioHeader from '$lib/ds/studio/StudioHeader.svelte';
	import SlideThumb from '$lib/ds/studio/SlideThumb.svelte';
	import SlideNav from '$lib/ds/studio/SlideNav.svelte';
	import StudioNotes from '$lib/ds/studio/StudioNotes.svelte';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import { slideSrc } from '$lib/design/deck';
	import { exportWithToasts, type ExportFormat } from '$lib/design/studioExport';
	import { approveVersion } from '$lib/design/studioApprove';
	import { phoneView } from '$lib/phone.svelte';
	import PhonePresentationStudio from './PhonePresentationStudio.svelte';
	import type { PageData } from './$types';

	let { data }: { data: Extract<PageData, { kind: 'presentation' }> } = $props();

	const phone = phoneView(untrack(() => Boolean(data.phone)));

	const deck = $derived(data.studio.deck);
	const slides = $derived(data.studio.slides);
	let current = $state(0);
	let stage: HTMLIFrameElement | undefined = $state();
	let width = $state(0);
	const slideWidth = $derived(Math.min(width - 48, 1040));

	function show(index: number) {
		current = Math.max(0, Math.min(index, slides.length - 1));
		stage?.contentWindow?.postMessage({ type: 'preview-goto', idx: current }, '*');
	}

	let approved = $state<number | null>(null);
	const approvedVersion = $derived(approved ?? data.studio.approval?.version ?? null);
	let approving = $state(false);
	async function approve() {
		if (!deck || approving) return;
		approving = true;
		const kept = await approveVersion(data.project.session_id, deck.version);
		approving = false;
		if (kept) approved = deck.version;
		else toasts.show({ kind: 'error', title: m.studio_approve_failed() });
	}
	const exportAs = (format: ExportFormat) => deck && void exportWithToasts(data.project.session_id, deck.version, format);
	const exportItems = $derived([
		{ label: m.studio_export_pdf(), icon: FileText, onselect: () => exportAs('pdf') },
		{ label: m.studio_export_pptx(), icon: Presentation, meta: m.studio_export_notes_kept(), onselect: () => exportAs('pptx') },
	]);
	const presentHref = $derived(deck ? `/design-preview/${encodeURIComponent(deck.preview_token)}/index.html#/${current + 1}` : '');
</script>

<svelte:head><title>{data.project.name} · {m.app_name()}</title></svelte:head>

{#if phone.current}
	<PhonePresentationStudio {data} approved={!!deck && approvedVersion === deck.version} {approving} onapprove={approve} onexport={(format) => exportAs(format)} />
{:else}
<div class="flex h-full min-h-0">
	<section aria-label={m.studio_presentation()} class="flex min-w-0 flex-1 flex-col">
		{#if deck}
			<StudioHeader title={data.project.name} sub={m.studio_deck_sub({ count: String(slides.length), version: String(deck.version) })}>
				{#snippet actions()}
					<Button variant="secondary" label={m.studio_present()} iconEnd={Play} href={presentHref} external />
					<Menu items={exportItems} title={m.studio_export_title({ version: String(deck.version) })} align="end">
						{#snippet trigger(props)}<Button variant="secondary" label={m.studio_export()} iconEnd={ChevronDown} {...props} />{/snippet}
					</Menu>
					{#if approvedVersion === deck.version}
						<span class="inline-flex items-center gap-1.5 text-ui text-text-2"><Check size={14} aria-hidden="true" />{m.studio_approved_version({ version: String(deck.version) })}</span>
					{:else}
						<Button label={m.studio_approve_version({ version: String(deck.version) })} iconEnd={Check} loading={approving} onclick={approve} />
					{/if}
				{/snippet}
			</StudioHeader>
			<div class="flex min-h-0 flex-1">
				<nav aria-label={m.studio_slides()} class="flex w-40 shrink-0 flex-col gap-0.5 overflow-y-auto border-r border-border px-2 py-3">
					{#each slides as item, index (index)}
						<SlideThumb number={index + 1} title={item.title} current={index === current} onpick={() => show(index)}>
							{#snippet slide()}<iframe title="" tabindex="-1" loading="lazy" sandbox="allow-scripts" src={slideSrc(deck.preview_token, index)} class="size-full border-0"></iframe>{/snippet}
						</SlideThumb>
					{/each}
				</nav>
				<div bind:clientWidth={width} class="flex min-w-0 flex-1 flex-col items-center gap-3 overflow-y-auto p-6">
					{#if width > 0}
						<iframe
							bind:this={stage}
							title={m.studio_slide_label({ number: String(current + 1), title: slides[current]?.title || m.studio_slide_untitled() })}
							sandbox="allow-scripts"
							src={slideSrc(deck.preview_token, 0)}
							onload={() => show(current)}
							style="width: {slideWidth}px; height: {Math.round((slideWidth * 9) / 16)}px"
							class="shrink-0 rounded-xs border-0 outline -outline-offset-1 outline-border"
						></iframe>
					{/if}
					<SlideNav index={current} count={slides.length} onprev={() => show(current - 1)} onnext={() => show(current + 1)} />
					<div class="w-full" style="max-width: {slideWidth}px"><StudioNotes notes={slides[current]?.notes ?? ''} /></div>
				</div>
			</div>
		{:else}
			<StudioHeader title={data.project.name} sub={m.studio_deck_making()} />
			<div role="status" class="m-auto flex max-w-96 flex-col items-center gap-2 p-8 text-center">
				<Mascot agent="sora" size={32} live />
				<p class="text-body font-medium text-text">{m.studio_deck_empty_title()}</p>
				<p class="text-ui text-text-2">{m.studio_deck_empty_body()}</p>
			</div>
		{/if}
	</section>
	<aside aria-label={m.studio_sora_panel()} class="flex w-90 shrink-0 flex-col border-l border-border max-lg:hidden">
		<div class="flex h-13.25 shrink-0 items-center gap-2 border-b border-border px-4 pb-px">
			<Mascot agent="sora" size={20} live />
			<span class="text-ui font-medium text-text">Sora</span>
			{#if deck}<span class="truncate font-mono text-label text-text-3">{m.studio_version({ version: deck.version })}</span>{/if}
		</div>
		<div class="flex min-h-0 flex-1 flex-col"><ChatView {data} pane /></div>
	</aside>
</div>
{/if}
