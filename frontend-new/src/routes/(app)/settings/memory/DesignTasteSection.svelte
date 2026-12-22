<script lang="ts">
	import '$lib/ui/tokens.css';
	import { MessageSquare } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { DesignTasteLesson } from '$lib/adapters/api';
	import { dayMonth } from '$lib/settings/profile';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Card from '$lib/ui/primitives/Card.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';

	type Props = {
		lessons: DesignTasteLesson[] | null;
		theme?: string;
		onforget: (id: string) => Promise<boolean>;
		onretry: () => void;
	};

	let { lessons, theme = 'system', onforget, onretry }: Props = $props();

	const SUBJECTS: Record<string, () => string> = {
		fnb: m.design_taste_subject_fnb,
		clinic: m.design_taste_subject_clinic,
		fintech: m.design_taste_subject_fintech,
		hospitality: m.design_taste_subject_hospitality,
		ecommerce: m.design_taste_subject_ecommerce,
		devtools: m.design_taste_subject_devtools,
		education: m.design_taste_subject_education,
		saas: m.design_taste_subject_saas,
	};
	const language = getLocale();
	const listed = new Intl.ListFormat(language, { type: 'conjunction' });

	const nameOf = (lesson: DesignTasteLesson) => lesson.direction ?? lesson.comment ?? lesson.summary;
	const sentenceOf = (lesson: DesignTasteLesson) => {
		if (lesson.direction) return m.design_taste_picked({ name: lesson.direction });
		return lesson.comment ? m.design_taste_asked({ comment: lesson.comment }) : lesson.summary;
	};
	function aboutOf(lesson: DesignTasteLesson): string {
		const subject = (SUBJECTS[lesson.subject] ?? m.design_taste_subject_any)();
		return lesson.fonts.length ? m.design_taste_with_fonts({ subject, fonts: listed.format(new Set(lesson.fonts)) }) : subject;
	}

	let forgetting = $state<DesignTasteLesson | null>(null);
	let busy = $state(false);

	async function forget() {
		if (!forgetting) return;
		busy = true;
		const gone = await onforget(forgetting.id);
		busy = false;
		if (gone) forgetting = null;
	}
</script>

<section class="dt-root" data-nv-root data-theme={theme} aria-labelledby="design-taste-title">
	<div class="dt-body">
		<header class="dt-heading">
			<Mascot agent="sora" size={20} live={false} />
			<h2 id="design-taste-title" class="dt-title">{m.design_taste_title()}</h2>
		</header>

		{#if lessons === null}
			<StateBanner kind="error" title={m.design_taste_failed()} actionLabel={m.files_try_again()} onAction={onretry} />
		{:else if lessons.length === 0}
			<div class="dt-empty">
				<Mascot agent="sora" size={96} />
				<p>{m.design_taste_empty()}</p>
				<Button size="sm" href="/chat/new?crew=sora">{m.design_taste_start()}</Button>
			</div>
		{:else}
			<Card padding="none">
				<ul class="dt-list">
					{#each lessons as lesson (lesson.id)}
						<li class="dt-row">
							<span class="dt-mark" style:background={lesson.ground} aria-hidden="true">
								{#if !lesson.ground}<Icon icon={MessageSquare} size={14} />{/if}
							</span>
							<div class="dt-copy">
								<p class="dt-sentence">{sentenceOf(lesson)}</p>
								<p class="dt-about">{aboutOf(lesson)}</p>
							</div>
							<time class="dt-date" datetime={lesson.created_at}>{dayMonth(new Date(lesson.created_at), language)}</time>
							<Button variant="ghost" size="sm" ariaLabel={m.design_taste_forget_one({ name: nameOf(lesson) })} onclick={() => (forgetting = lesson)}>
								{m.memory_forget()}
							</Button>
						</li>
					{/each}
				</ul>
			</Card>
		{/if}
	</div>

	<Dialog open={forgetting !== null} title={m.design_taste_forget_title()} size="sm" onclose={() => (forgetting = null)}>
		<p class="dt-question">{forgetting ? sentenceOf(forgetting) : ''}</p>
		<p class="dt-warning">{m.design_taste_forget_body()}</p>
		{#snippet footer()}
			<Button onclick={() => (forgetting = null)}>{m.action_cancel()}</Button>
			<Button variant="danger" loading={busy} onclick={forget}>{m.memory_forget()}</Button>
		{/snippet}
	</Dialog>
</section>

<style>
	.dt-root {
		background: transparent;
	}

	.dt-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
		container-type: inline-size;
	}

	.dt-heading {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.dt-title {
		margin: 0;
		color: var(--nv-text);
		font-size: var(--nv-text-md);
		font-weight: 500;
	}

	.dt-list {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.dt-row {
		display: grid;
		grid-template-columns: 28px minmax(0, 1fr) auto auto;
		align-items: center;
		gap: 12px;
		padding: 12px 8px 12px 16px;
	}

	.dt-row + .dt-row {
		border-top: 1px solid var(--nv-border);
	}

	.dt-mark {
		display: grid;
		width: 28px;
		height: 28px;
		place-items: center;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-sm);
		color: var(--nv-text-3);
	}

	.dt-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 4px;
	}

	.dt-copy p {
		margin: 0;
		overflow-wrap: anywhere;
	}

	.dt-sentence {
		color: var(--nv-text);
		font-size: var(--nv-text-md);
	}

	.dt-about,
	.dt-date {
		color: var(--nv-text-2);
		font-size: var(--nv-text-sm);
	}

	.dt-date {
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.dt-empty {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		padding: 32px 16px;
		border-radius: var(--nv-r-lg);
		background: radial-gradient(50% 50% at 50% 50%, var(--nv-aura-4), transparent);
		text-align: center;
	}

	.dt-empty p {
		margin: 0;
		color: var(--nv-text);
		font-size: var(--nv-text-md);
		text-wrap: balance;
	}

	.dt-question,
	.dt-warning {
		margin: 0;
		color: var(--nv-text);
		font-size: var(--nv-text-md);
		overflow-wrap: anywhere;
	}

	.dt-warning {
		margin-top: 8px;
		color: var(--nv-text-2);
	}

	@container (max-width: 480px) {
		.dt-row {
			grid-template-columns: 28px minmax(0, 1fr) auto;
		}

		.dt-date {
			display: none;
		}

		.dt-body :global(.nv-btn) {
			min-height: 44px;
		}
	}
</style>
