<script lang="ts">
	import { tick } from 'svelte';
	import { Check, Download, FileText, Play, Presentation } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import ChatView from '$lib/chat/ChatView.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import PhoneBackBar from '$lib/ds/chrome/PhoneBackBar.svelte';
	import NavBar from '$lib/ds/mobile/NavBar.svelte';
	import PhoneButton from '$lib/ds/mobile/PhoneButton.svelte';
	import SheetRow from '$lib/ds/mobile/SheetRow.svelte';
	import BottomSheet from '$lib/ds/overlays/BottomSheet.svelte';
	import PhoneAskBar from '$lib/ds/projects/PhoneAskBar.svelte';
	import { phoneScreen } from '$lib/ds/shells/phoneScreen.svelte';
	import SlideNav from '$lib/ds/studio/SlideNav.svelte';
	import SlideThumb from '$lib/ds/studio/SlideThumb.svelte';
	import StudioNotes from '$lib/ds/studio/StudioNotes.svelte';
	import { slideSrc } from '$lib/design/deck';
	import type { ExportFormat } from '$lib/design/studioExport';
	import type { PageData } from './$types';

	// Flow / Mobile Presentation Studio — A deck from Sora (kchOv), Screen / Look through (w9p0w): back to
	// Projects, the title at 22 with what the deck is, the slide the screen's width (swiped, or the arrows
	// under it), the strip of slides, the notes, then Present · Export · Approve and Sora's ask bar. Export
	// opens the pen's sheet (Screen / Export Sb9MI); the ask bar opens the deck's chat with Sora, under its
	// own nav bar (Screen / Ask for a change g6p8rh), and back returns to the deck. A screen inside
	// Projects: no tab bar under it.
	type Props = {
		data: Extract<PageData, { kind: 'presentation' }>;
		approved: boolean;
		approving: boolean;
		onapprove: () => void;
		onexport: (format: ExportFormat) => void;
	};
	let { data, approved, approving, onapprove, onexport }: Props = $props();

	const deck = $derived(data.studio.deck);
	const slides = $derived(data.studio.slides);
	let current = $state(0);
	let stage: HTMLIFrameElement | undefined = $state();
	let strip: HTMLElement | undefined = $state();
	let exporting = $state(false);
	let asking = $state(false);

	const screen = phoneScreen();
	$effect(() => {
		screen.inside = true;
		return () => (screen.inside = false);
	});

	function show(index: number) {
		current = Math.max(0, Math.min(index, slides.length - 1));
		stage?.contentWindow?.postMessage({ type: 'preview-goto', idx: current }, '*');
		const picked = current;
		void tick().then(() => strip?.querySelector(`[data-slide="${picked}"]`)?.scrollIntoView({ block: 'nearest', inline: 'nearest' }));
	}

	let swipeFrom: number | null = null;
	function onpointerup(event: PointerEvent) {
		if (swipeFrom === null) return;
		const moved = event.clientX - swipeFrom;
		swipeFrom = null;
		if (Math.abs(moved) > 40) show(current + (moved < 0 ? 1 : -1));
	}

	function pick(format: ExportFormat) {
		exporting = false;
		onexport(format);
	}

	const presentHref = $derived(deck ? `/design-preview/${encodeURIComponent(deck.preview_token)}/index.html#/${current + 1}` : '');
</script>

{#if asking}
	<div class="flex h-full min-h-0 flex-col bg-bg">
		<NavBar title={data.project.name} who={{ agent: 'sora', name: 'Sora' }} onback={() => (asking = false)} />
		<div class="flex min-h-0 flex-1 flex-col"><ChatView {data} pane placeholder={m.studio_message_sora()} /></div>
	</div>
{:else}
	<section aria-label={m.studio_presentation()} class="flex h-full min-h-0 flex-col bg-bg">
		<PhoneBackBar label={m.nav_projects()} href="/projects" />
		<div class="flex flex-col gap-1 px-5 pt-1 pb-3.5">
			<h1 class="text-phone-display font-semibold tracking-phone-display text-text">{data.project.name}</h1>
			<p class="font-mono text-label text-text-3">{deck ? m.studio_deck_sub({ count: String(slides.length), version: String(deck.version) }) : m.studio_deck_making()}</p>
		</div>
		{#if deck}
			<div class="flex min-h-0 flex-1 flex-col overflow-y-auto">
				<div class="px-4">
					<div class="relative aspect-video w-full overflow-hidden">
						<iframe
							bind:this={stage}
							title={m.studio_slide_label({ number: String(current + 1), title: slides[current]?.title || m.studio_slide_untitled() })}
							sandbox="allow-scripts"
							src={slideSrc(deck.preview_token, 0)}
							onload={() => show(current)}
							class="pointer-events-none size-full border-0"
						></iframe>
						<div
							aria-hidden="true"
							data-part="swipe"
							class="absolute inset-0 touch-pan-y"
							onpointerdown={(event) => (swipeFrom = event.clientX)}
							{onpointerup}
							onpointercancel={() => (swipeFrom = null)}
						></div>
					</div>
				</div>
				<div class="flex justify-center py-1.5">
					<SlideNav index={current} count={slides.length} onprev={() => show(current - 1)} onnext={() => show(current + 1)} />
				</div>
				<nav bind:this={strip} aria-label={m.studio_slides()} class="flex shrink-0 gap-1 overflow-x-auto px-2">
					{#each slides as item, index (index)}
						<div data-slide={index} class="shrink-0">
							<SlideThumb number={index + 1} title={item.title} current={index === current} onpick={() => show(index)}>
								{#snippet slide()}<iframe title="" tabindex="-1" loading="lazy" sandbox="allow-scripts" src={slideSrc(deck.preview_token, index)} class="size-full border-0"></iframe>{/snippet}
							</SlideThumb>
						</div>
					{/each}
				</nav>
				<div class="px-4 py-2.5"><StudioNotes notes={slides[current]?.notes ?? ''} /></div>
				<div class="flex-1"></div>
			</div>
			<div class="flex gap-2 px-4 py-2">
				<PhoneButton variant="secondary" label={m.studio_present()} icon={Play} href={presentHref} external />
				<PhoneButton variant="secondary" label={m.studio_export()} icon={Download} onclick={() => (exporting = true)} />
				{#if approved}
					<PhoneButton variant="secondary" label={m.studio_approved()} icon={Check} disabled />
				{:else}
					<PhoneButton label={m.studio_phone_approve()} icon={Check} disabled={approving} onclick={onapprove} />
				{/if}
			</div>
		{:else}
			<div role="status" class="m-auto flex max-w-80 flex-col items-center gap-2 p-8 text-center">
				<Mascot agent="sora" size={32} live />
				<p class="text-phone font-medium text-text">{m.studio_deck_empty_title()}</p>
				<p class="text-phone-sm text-text-2">{m.studio_deck_empty_body()}</p>
			</div>
		{/if}
		<div class="px-4 pt-1 pb-2"><PhoneAskBar agent="sora" label={m.studio_ask_sora()} onask={() => (asking = true)} /></div>
	</section>
	{#if deck}
		<BottomSheet bind:open={exporting} title={m.studio_export_title({ version: String(deck.version) })} subtitle={m.studio_export_pick()}>
			<SheetRow icon={FileText} label={m.studio_export_pdf()} meta={m.studio_export_pdf_pages()} more onclick={() => pick('pdf')} />
			<SheetRow icon={Presentation} label={m.studio_export_pptx()} meta={m.studio_export_notes_kept()} more onclick={() => pick('pptx')} />
		</BottomSheet>
	{/if}
{/if}
