<script lang="ts">
	import { ArrowRight, ChevronRight, ExternalLink, FileText } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Button from '$lib/ds/actions/Button.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import CheckMark from '$lib/ds/inputs/CheckMark.svelte';

	// Legal / Acceptance gate (yhiju, tpJFj) and Welcome consent (sUnYD, XqzML); on a phone the sheets
	// Szzj4, wI2PL, V057bg, Bkab2. One gate for every way an account is made: a new account (nothing
	// ever agreed to, `welcome`) is welcomed, with an unticked marketing opt-in; an account whose
	// agreed version is out of date is asked again, without it. Both name the Terms and the Privacy
	// Policy with their versions (each opens in a new tab), and ask "18 or older and agree": the
	// accept button waits for that box. The only other way out is Sign out: no close, no Escape, no
	// tap outside.
	// Desktop: a dialog styled as the design system's (440, surface, border-strong, the float shadow):
	// title 15 / 500, the line at 13 / 1.5, the documents in a bordered list, the boxes, then the
	// footer: Sign out (text-3) and the primary accept. Phone: a sheet with the grabber, the title at
	// 20, the documents in a card of 56 rows ("v1.0 · what it covers"), the boxes, and the accept the
	// sheet's width at 48 over Sign out. The phone's boxes are the design system's 16 (the pen's 20
	// has no checkbox of its own), with the label as their target.
	type Document = { key: 'terms' | 'privacy'; version: string; href: string };
	type Props = {
		welcome: boolean;
		/** Terms first, then the Privacy Policy. */
		documents: Document[];
		phone?: boolean;
		saving?: boolean;
		error?: string;
		onaccept: (marketing: boolean) => void;
		onsignout: () => void;
	};
	let { welcome, documents, phone = false, saving = false, error, onaccept, onsignout }: Props = $props();

	const id = $props.id();
	let agreed = $state(false);
	let marketing = $state(false);

	const terms = $derived(documents.find((doc) => doc.key === 'terms'));
	const privacy = $derived(documents.find((doc) => doc.key === 'privacy'));
	const rows = $derived(
		documents.map((doc) =>
			doc.key === 'terms'
				? { ...doc, title: m.legal_gate_terms(), about: m.legal_gate_terms_about(), short: m.legal_gate_terms_short() }
				: { ...doc, title: m.legal_gate_privacy(), about: m.legal_gate_privacy_about(), short: m.legal_gate_privacy_short() },
		),
	);
	const title = $derived(welcome ? m.legal_welcome_title() : m.legal_gate_title());
	const body = $derived(welcome ? (phone ? m.legal_welcome_body_phone() : m.legal_welcome_body()) : phone ? m.legal_gate_body_phone() : m.legal_gate_body());
	const acceptLabel = $derived(welcome ? m.legal_welcome_accept() : m.legal_gate_accept());

	function modal(dialog: HTMLDialogElement) {
		dialog.showModal();
		dialog.focus();
	}

	function accept() {
		if (agreed && !saving) onaccept(welcome && marketing);
	}
</script>

{#snippet consent()}
	<div class={['flex', phone ? 'gap-3' : 'gap-2.5']}>
		<span class="inline-flex pt-0.5"><CheckMark id="{id}-agree" bind:checked={agreed} aria-describedby={error ? `${id}-error` : undefined} /></span>
		<label for="{id}-agree" class="min-w-0 flex-1 cursor-pointer text-ui leading-normal text-text">
			{m.legal_gate_consent_before()}
			<a href={terms?.href} target="_blank" rel="noopener" class="font-medium underline underline-offset-2">{m.legal_gate_terms()}</a>
			{m.legal_gate_consent_and()}
			<a href={privacy?.href} target="_blank" rel="noopener" class="font-medium underline underline-offset-2">{m.legal_gate_privacy()}</a>.
		</label>
	</div>
	{#if welcome}
		<div class={['flex', phone ? 'gap-3' : 'gap-2.5']}>
			<span class="inline-flex pt-0.5"><CheckMark id="{id}-marketing" bind:checked={marketing} aria-describedby="{id}-marketing-hint" /></span>
			<span class="flex min-w-0 flex-1 flex-col gap-0.5">
				<label for="{id}-marketing" class="cursor-pointer text-ui leading-normal text-text">{m.legal_gate_marketing()}</label>
				<span id="{id}-marketing-hint" class="text-caption text-text-3">{phone ? m.legal_gate_marketing_hint_phone() : m.legal_gate_marketing_hint()}</span>
			</span>
		</div>
	{/if}
	{#if error}<p id="{id}-error" role="alert" class="text-caption text-danger">{error}</p>{/if}
{/snippet}

{#if phone}
	<dialog
		use:modal
		tabindex="-1"
		aria-labelledby="{id}-title"
		aria-describedby="{id}-body"
		oncancel={(event) => event.preventDefault()}
		class="fixed inset-x-0 top-auto bottom-0 m-0 h-auto max-h-dvh w-full max-w-none bg-transparent p-0 text-text outline-none backdrop:bg-overlay"
	>
		<div data-sheet class="flex max-h-dvh flex-col overflow-y-auto rounded-t-sheet border-t border-border-strong bg-surface">
			<span aria-hidden="true" class="flex justify-center pt-2 pb-1"><span class="h-1.25 w-9 rounded-full bg-border-strong"></span></span>
			<div class="flex flex-col gap-4 px-5 pt-3 pb-4">
				<h2 id="{id}-title" class="text-heading font-medium text-text">{title}</h2>
				<p id="{id}-body" class="text-ui leading-normal text-text-2">{body}</p>
				<ul class="flex flex-col rounded-xl bg-bg outline -outline-offset-1 outline-border">
					{#each rows as row, index (row.key)}
						<li class={[index < rows.length - 1 && 'border-b border-border']}>
							<a href={row.href} target="_blank" rel="noopener" class="flex h-14 items-center gap-3 px-3.5 outline-offset-2 focus-visible:outline-2 focus-visible:outline-focus">
								<span class="inline-flex shrink-0 text-text-2"><Icon icon={FileText} size={18} /></span>
								<span class="flex min-w-0 flex-1 flex-col gap-0.5">
									<span class="text-ui font-medium text-text">{row.title}</span>
									<span class="truncate text-caption text-text-3">v{row.version} · {row.short}</span>
								</span>
								<span class="inline-flex shrink-0 text-text-3"><Icon icon={ChevronRight} size={14} /></span>
							</a>
						</li>
					{/each}
				</ul>
				{@render consent()}
			</div>
			<div class="flex flex-col gap-2 px-5 pt-1 pb-8.5">
				<button
					type="button"
					disabled={!agreed || saving}
					onclick={accept}
					class="flex h-12 w-full cursor-pointer items-center justify-center rounded-lg bg-accent text-body font-medium text-accent-ink outline-offset-2 focus-visible:outline-2 focus-visible:outline-focus disabled:cursor-default disabled:opacity-40"
				>
					{acceptLabel}
				</button>
				<button type="button" onclick={onsignout} class="flex h-10 w-full cursor-pointer items-center justify-center rounded-lg text-ui text-text-3 outline-offset-2 hover:text-text focus-visible:outline-2 focus-visible:outline-focus">
					{m.legal_gate_sign_out()}
				</button>
			</div>
		</div>
	</dialog>
{:else}
	<dialog
		use:modal
		tabindex="-1"
		aria-labelledby="{id}-title"
		aria-describedby="{id}-body"
		oncancel={(event) => event.preventDefault()}
		class="m-auto max-w-full bg-transparent p-0 text-text outline-none backdrop:bg-overlay"
	>
		<div class="flex w-110 max-w-full flex-col overflow-hidden rounded-md bg-surface text-text shadow-float outline -outline-offset-1 outline-border-strong">
			<div class="flex flex-col gap-3 p-5">
				<h2 id="{id}-title" class="text-body font-medium text-text">{title}</h2>
				<p id="{id}-body" class="text-ui leading-normal text-text-2">{body}</p>
				<ul class="flex flex-col rounded-sm outline -outline-offset-1 outline-border">
					{#each rows as row, index (row.key)}
						<li class={[index < rows.length - 1 && 'border-b border-border']}>
							<a href={row.href} target="_blank" rel="noopener" class="flex items-center gap-2.5 px-3 py-2.5 outline-offset-1 hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-focus">
								<span class="inline-flex shrink-0 text-text-3"><Icon icon={FileText} size={14} /></span>
								<span class="flex min-w-0 flex-1 flex-col gap-0.5">
									<span class="text-ui font-medium text-text">{row.title}</span>
									<span class="text-caption text-text-3">{row.about}</span>
								</span>
								<span class="shrink-0 font-mono text-label text-text-3">v{row.version}</span>
								<span class="inline-flex shrink-0 text-text-3"><Icon icon={ExternalLink} size={14} label={m.legal_gate_open({ title: row.title })} /></span>
							</a>
						</li>
					{/each}
				</ul>
				{@render consent()}
			</div>
			<div class="flex items-center justify-between gap-3 border-t border-border px-5 pt-2.75 pb-3">
				<button type="button" onclick={onsignout} class="cursor-pointer rounded-xs text-ui text-text-3 outline-offset-2 hover:text-text focus-visible:outline-2 focus-visible:outline-focus">{m.legal_gate_sign_out()}</button>
				<Button label={acceptLabel} iconEnd={ArrowRight} disabled={!agreed} loading={saving} onclick={accept} />
			</div>
		</div>
	</dialog>
{/if}
