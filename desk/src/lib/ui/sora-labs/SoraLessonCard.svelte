<script lang="ts">
	import Button from '$ds/actions/Button.svelte';
	import TextArea from '$ds/admin/TextArea.svelte';
	import { fmtDate, today } from '$lib/domain/dates';
	import { LESSON_LENGTH, LESSON_MEDIA, LESSON_SUBJECTS, lessonProblem, type LessonStatus, type SoraLesson } from '$lib/domain/sora-lessons';

	let { lesson, ondecide }: { lesson: SoraLesson; ondecide: (lesson: SoraLesson, status: LessonStatus, summary?: string) => Promise<void> } = $props();

	let editing = $state(false);
	let wording = $state('');
	let sending = $state<LessonStatus | null>(null);

	const dayOf = (moment: string | null) => (moment ? fmtDate(today(new Date(moment))) : '');
	const problem = $derived(lessonProblem(wording.trim()));
	const facts = $derived([LESSON_SUBJECTS[lesson.vertical], LESSON_MEDIA[lesson.modality]]);
	const history = $derived(
		lesson.status === 'pending'
			? `Proposed by ${lesson.proposed_by}, ${dayOf(lesson.created_at)}`
			: `${lesson.status === 'approved' ? 'Approved' : 'Declined'} by ${lesson.decided_by}, ${dayOf(lesson.decided_at)}`,
	);

	async function decide(status: LessonStatus, summary?: string) {
		sending = status;
		await ondecide(lesson, status, summary);
		sending = null;
	}

	function edit() {
		wording = lesson.summary;
		editing = true;
	}
</script>

<li class="flex flex-col gap-3 px-4 py-4">
	{#if editing}
		<TextArea label="Lesson" bind:value={wording} rows={3} maxlength={LESSON_LENGTH} error={problem ?? undefined} disabled={sending !== null} />
		<div class="flex flex-wrap gap-2">
			<Button label="Approve this wording" loading={sending === 'approved'} disabled={problem !== null || sending !== null} onclick={() => decide('approved', wording)} />
			<Button variant="ghost" label="Cancel" disabled={sending !== null} onclick={() => (editing = false)} />
		</div>
	{:else}
		<div class="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between sm:gap-6">
			<div class="flex min-w-0 flex-col gap-1.5">
				<p class="text-ui break-words text-text">{lesson.summary}</p>
				{#if lesson.why}<p class="text-caption break-words text-text-2">{lesson.why}</p>{/if}
				<p class="flex flex-wrap gap-x-4 gap-y-1 text-caption text-text-3">
					{#each facts as fact (fact)}<span>{fact}</span>{/each}
					<span>{history}</span>
				</p>
			</div>
			<div class="flex shrink-0 flex-wrap gap-2">
				{#if lesson.status === 'pending'}
					<Button variant="secondary" label="Approve" loading={sending === 'approved'} disabled={sending !== null} onclick={() => decide('approved')} />
					<Button variant="ghost" label="Edit" disabled={sending !== null} onclick={edit} />
					<Button variant="ghost-danger" label="Decline" loading={sending === 'declined'} disabled={sending !== null} onclick={() => decide('declined')} />
				{:else if lesson.status === 'approved'}
					<Button variant="ghost-danger" label="Stop using" loading={sending === 'declined'} disabled={sending !== null} onclick={() => decide('declined')} />
				{:else}
					<Button variant="ghost" label="Review again" loading={sending === 'pending'} disabled={sending !== null} onclick={() => decide('pending')} />
				{/if}
			</div>
		</div>
	{/if}
</li>
