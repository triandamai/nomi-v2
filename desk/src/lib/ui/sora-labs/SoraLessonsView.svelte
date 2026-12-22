<script lang="ts">
	import { Plus } from '@lucide/svelte';
	import { onMount } from 'svelte';
	import Button from '$ds/actions/Button.svelte';
	import TextArea from '$ds/admin/TextArea.svelte';
	import { LESSON_LENGTH, LESSON_MEDIA, LESSON_SUBJECTS, lessonProblem, type LessonStatus, type SoraLesson } from '$lib/domain/sora-lessons';
	import { api, FieldErrors, toast } from '$lib/ui/client.svelte';
	import Select from '$lib/ui/Select.svelte';
	import SoraLessonCard from './SoraLessonCard.svelte';

	const GROUPS: { status: LessonStatus; title: string; empty?: string }[] = [
		{ status: 'pending', title: 'Waiting for review', empty: 'Nothing to review.' },
		{ status: 'approved', title: 'Approved', empty: 'No approved lessons yet.' },
		{ status: 'declined', title: 'Declined' },
	];
	const DECIDED: Record<LessonStatus, string> = { approved: 'Lesson approved', declined: 'Lesson declined', pending: 'Back in review' };
	const choices = (names: Record<string, string>) => Object.entries(names).map(([value, label]) => ({ value, label }));

	let lessons = $state<SoraLesson[] | null>(null);
	let loadFailed = $state(false);
	let writing = $state(false);
	let sending = $state(false);
	let tried = $state(false);
	let draft = $state({ summary: '', why: '', vertical: 'general', modality: 'design' });

	const problem = $derived(lessonProblem(draft.summary.trim()));

	onMount(load);

	async function load() {
		loadFailed = false;
		const response = await fetch('/api/sora-labs/lessons').catch(() => null);
		if (response?.ok) lessons = (await response.json()).lessons;
		else loadFailed = true;
	}

	function explain(failure: unknown) {
		if (failure instanceof FieldErrors) toast('Portal didn’t accept that lesson. Reload the page and try again.');
	}

	async function decide(lesson: SoraLesson, status: LessonStatus, summary?: string) {
		await api('PATCH', `/api/sora-labs/lessons/${lesson.id}`, { from: lesson.status, status, summary }, DECIDED[status]).catch(explain);
		await load();
	}

	async function propose(event: SubmitEvent) {
		event.preventDefault();
		tried = true;
		if (problem) return;
		sending = true;
		try {
			const { added, refused } = await api<{ added: number; refused: { problem: string }[] }>('POST', '/api/sora-labs/lessons', { lessons: [draft] });
			if (refused.length > 0) return toast(refused[0].problem);
			toast(added ? 'Lesson added for review' : 'Sora Labs already has this lesson');
			draft = { summary: '', why: '', vertical: 'general', modality: 'design' };
			writing = false;
			tried = false;
			await load();
		} catch (failure) {
			explain(failure);
		} finally {
			sending = false;
		}
	}
</script>

<div class="flex flex-col gap-6">
	<div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
		<p class="max-w-prose text-ui text-text-2">Approved lessons guide every design Sora makes, starting with the next Nomi release.</p>
		{#if !writing}<div class="shrink-0"><Button variant="secondary" label="Add a lesson" iconStart={Plus} onclick={() => (writing = true)} /></div>{/if}
	</div>

	{#if writing}
		<form onsubmit={propose} class="flex flex-col gap-4 rounded-md border border-border bg-surface p-4" aria-label="Add a lesson">
			<TextArea label="Lesson" bind:value={draft.summary} rows={2} maxlength={LESSON_LENGTH} placeholder="Line up prices with tabular numerals so columns don’t jump." error={tried ? (problem ?? undefined) : undefined} disabled={sending} />
			<TextArea label="Why" bind:value={draft.why} rows={2} maxlength={400} helper="Where you saw it go wrong. Only the team reads this." disabled={sending} />
			<div class="grid gap-4 sm:grid-cols-2">
				<Select label="Subject" bind:value={draft.vertical} options={choices(LESSON_SUBJECTS)} disabled={sending} />
				<Select label="Kind of work" bind:value={draft.modality} options={choices(LESSON_MEDIA)} disabled={sending} />
			</div>
			<div class="flex gap-2">
				<Button type="submit" label="Add for review" loading={sending} disabled={sending} />
				<Button variant="ghost" label="Cancel" disabled={sending} onclick={() => (writing = false)} />
			</div>
		</form>
	{/if}

	{#if loadFailed}
		<div role="alert" class="flex flex-col items-start gap-3 rounded-md border border-border bg-surface p-4">
			<p class="text-ui text-text">The lessons didn’t load.</p>
			<Button variant="secondary" label="Try again" onclick={load} />
		</div>
	{:else if !lessons}
		<div role="status" aria-label="Loading lessons" class="flex flex-col gap-2">
			{#each [1, 2, 3] as row (row)}<div class="h-16 animate-pulse rounded-md bg-surface-2 motion-reduce:animate-none"></div>{/each}
		</div>
	{:else}
		{#each GROUPS as group (group.status)}
			{@const inGroup = lessons.filter((lesson) => lesson.status === group.status)}
			{#if inGroup.length > 0 || group.empty}
				<section class="overflow-hidden rounded-md border border-border bg-surface" aria-label={group.title}>
					<div class="flex items-center justify-between gap-2 border-b border-border px-4 py-3">
						<h2 class="text-ui font-semibold text-text">{group.title}</h2>
						<span class="font-mono text-label text-text-3 tabular-nums">{inGroup.length}</span>
					</div>
					{#if inGroup.length === 0}
						<p class="px-4 py-6 text-ui text-text-3">{group.empty}</p>
					{:else}
						<ul class="divide-y divide-border">
							{#each inGroup as lesson (`${lesson.id}:${lesson.status}`)}<SoraLessonCard {lesson} ondecide={decide} />{/each}
						</ul>
					{/if}
				</section>
			{/if}
		{/each}
	{/if}
</div>
