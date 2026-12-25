<script lang="ts">
	import { enhance } from '$app/forms';
	import type { SubmitFunction } from '@sveltejs/kit';
	import { tick, untrack } from 'svelte';
	import { cubicOut } from 'svelte/easing';
	import { prefersReducedMotion } from 'svelte/motion';
	import { fly } from 'svelte/transition';
	import { appExamples } from '$lib/home/examples';
	import { legalHref, legalLang } from '$lib/legal/links';
	import { m } from '$lib/paraglide/messages';
	import { getLocale, setLocale } from '$lib/paraglide/runtime';
	import AuthStep from '$lib/ui/blocks/AuthStep.svelte';
	import WorkspacePreview from '$lib/ui/blocks/WorkspacePreview.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import AuthShell from '$lib/ui/shells/AuthShell.svelte';
	import type { StepFailure } from './+page.server';

	let { data, form } = $props();

	const locale = getLocale();
	const otherLocale = locale === 'en' ? 'id' : 'en';
	const lang = legalLang(locale);
	const failure = $derived((form as StepFailure | null)?.step === data.step ? (form as StepFailure) : null);
	const alert = $derived(failure?.failed ? { title: m.onb_failed() } : undefined);

	let pending = $state<string | null>(null);
	const submit =
		(name: string): SubmitFunction =>
		({ cancel }) => {
			if (pending) return cancel();
			pending = name;
			return async ({ update }) => {
				await update({ reset: false });
				pending = null;
			};
		};

	const act = (name: string) => `?/${name}${data.redirectTo ? `&redirect_to=${encodeURIComponent(data.redirectTo)}` : ''}`;

	let name = $state(untrack(() => failure?.values.name ?? data.name));
	const firstName = $derived(name.trim().split(/\s+/)[0] ?? '');
	const starters = appExamples()
		.slice(0, 2)
		.map(({ label, prompt }) => ({ label, prompt, agent: 'koda' as const }));

	const documents = $derived([
		{ title: m.onb_consent_terms(), href: legalHref('ketentuan', lang), version: data.documents.terms },
		{ title: m.onb_consent_privacy(), href: legalHref('privasi', lang), version: data.documents.privacy },
	]);

	const heading = $derived(data.step === 'consent' ? [m.onb_consent_title(), m.onb_consent_sub()] : [m.onb_name_title(), m.onb_name_sub()]);

	let stepHost = $state<HTMLElement>();
	let seenStep = $state<string | null>(null);

	$effect(() => {
		const current = data.step;
		if (seenStep === null) {
			seenStep = current;
			return;
		}
		if (seenStep === current) return;
		seenStep = current;
		void tick().then(() => {
			stepHost?.querySelector<HTMLElement>('h1')?.focus();
		});
	});
</script>

<div class="fr-root" data-nv-root data-theme={data.theme}>
	<AuthShell layout="steps" homeHref={data.home} homeLabel={m.app_name()} previewLabel={m.onb_preview_label()}>
		{#snippet top()}
			<Button variant="ghost" size="sm" ariaLabel={m.public_language()} onclick={() => setLocale(otherLocale)}>{otherLocale.toUpperCase()}</Button>
		{/snippet}

		{#snippet preview()}
			<WorkspacePreview
				workspace=""
				{name}
				role=""
				greeting={firstName ? m.onb_preview_greeting({ name: firstName }) : m.onb_preview_greeting_anon()}
				composer={m.onb_preview_composer()}
				{starters}
				nav={[m.nav_home(), m.nav_chats(), m.nav_projects()]}
				highlight={data.step === 'name' ? 'profile' : null}
			/>
		{/snippet}

		{#snippet actions()}
			{#if data.step === 'consent'}
				<Button type="submit" form="fr-sign-out" variant="ghost" size="lg">{m.onb_consent_sign_out()}</Button>
				<Button type="submit" form="fr-step" variant="primary" size="lg" loading={pending === 'consent'}>{m.onb_consent_accept()}</Button>
			{:else}
				<Button type="submit" form="fr-step" variant="primary" size="lg" loading={pending === 'name'}>{m.onb_start()}</Button>
			{/if}
		{/snippet}

		<div class="fr-stage" bind:this={stepHost}>
			{#key data.step}
				<div class="fr-step" in:fly={{ y: prefersReducedMotion.current ? 0 : 8, duration: 250, easing: cubicOut }}>
					<AuthStep size="lg" title={heading[0]} subtitle={heading[1]} {alert}>
			{#if data.step === 'consent'}
				<ul class="fr-docs">
					{#each documents as doc (doc.href)}
						<li>
							<a class="fr-doc" href={doc.href} target="_blank" rel="noopener" aria-label={m.onb_consent_open({ title: doc.title })}>
								<span class="fr-doc-title">{doc.title}</span>
								{#if doc.version}<span class="fr-doc-meta">{m.onb_consent_version({ version: doc.version })}</span>{/if}
							</a>
						</li>
					{/each}
				</ul>
				<form id="fr-step" class="fr-form fr-checks" method="POST" action={act('consent')} novalidate use:enhance={submit('consent')}>
					<Checkbox name="agree" label={m.onb_consent_agree()} required error={failure?.fields.agree ? m.onb_consent_agree_required() : undefined} />
					<Checkbox name="marketing" label={m.onb_consent_marketing()} />
				</form>
				<form id="fr-sign-out" method="POST" action="/sign-out"></form>
			{:else}
				<form id="fr-step" class="fr-form" method="POST" action={act('name')} novalidate use:enhance={submit('name')}>
					<Input
						name="name"
						label={m.onb_name_label()}
						placeholder={m.onb_name_placeholder()}
						value={name}
						autocomplete="name"
						enterkeyhint="next"
						maxlength={80}
						required
						error={failure?.fields.name ? m.onb_name_required() : undefined}
						oninput={(next) => (name = next)}
					/>
				</form>
			{/if}
					</AuthStep>
				</div>
			{/key}
		</div>
	</AuthShell>
</div>

<style>
	.fr-root {
		min-height: 100svh;
		font-family: var(--nm-sans);
		-webkit-font-smoothing: antialiased;
	}

	.fr-stage {
		width: 100%;
	}

	.fr-step {
		width: 100%;
	}

	.fr-form {
		display: grid;
		gap: 28px;
	}

	.fr-checks {
		gap: 12px;
	}

	.fr-docs {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		overflow: clip;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		list-style: none;
	}

	.fr-docs li + li {
		border-top: 1px solid var(--nv-border);
	}

	.fr-doc {
		display: flex;
		min-height: 48px;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 14px;
		color: var(--nv-text);
		text-decoration: none;
	}

	.fr-doc:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	.fr-doc-title {
		font-size: 14px;
		font-weight: 600;
	}

	.fr-doc-meta {
		color: var(--nv-text-3);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
	}

	@media (hover: hover) {
		.fr-doc:hover {
			background: var(--nv-surface-2);
		}
	}
</style>
