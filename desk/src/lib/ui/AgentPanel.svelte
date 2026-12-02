<script lang="ts">
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { tick } from 'svelte';
	import { ArrowUp, Check, CircleAlert, History, LoaderCircle, Sparkles, X } from '@lucide/svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import Person from './Person.svelte';
	import { ui } from './client.svelte';
	import { agent, ask, loadAgentInfo } from './agent.svelte';
	import { memberName, timeAgo, type Workspace } from './ws';

	const ws = $derived(page.data.ws as Workspace);
	let input = $state('');
	let showHistory = $state(false);
	let scroller = $state<HTMLDivElement>();
	let field = $state<HTMLTextAreaElement>();

	const SUGGESTIONS = [
		'Plan next week for @nomibuild and give every rotation slot a topic',
		'Write a Reel script for my next @nomibuild slot',
		'Draft my 3 reels and 3 X posts for this week',
		'Turn the idea with the most +1s into a scheduled post',
		'How did our posts do in the last 30 days, and what should we do more of?',
	];

	function modal(d: HTMLDialogElement) {
		d.showModal();
		loadAgentInfo();
		tick().then(() => field?.focus());
	}
	$effect(() => {
		agent.turns.length;
		agent.turns.at(-1)?.steps.length;
		agent.turns.at(-1)?.reply;
		tick().then(() => scroller?.scrollTo({ top: scroller.scrollHeight, behavior: 'smooth' }));
	});
	function send(text = input) {
		if (!text.trim() || agent.running) return;
		input = '';
		showHistory = false;
		ask(text);
	}
	const k = (n?: number) => (n == null ? '' : n >= 1000 ? `${(n / 1000).toFixed(1)}k tokens` : `${n} tokens`);
</script>

{#if ui.agent}
	<dialog
		use:modal
		aria-label="Ask Nomi"
		onclose={() => (ui.agent = false)}
		onclick={(e) => e.target === e.currentTarget && (ui.agent = false)}
		class="m-0 ml-auto h-full max-h-full w-full max-w-130 bg-transparent p-0 text-text backdrop:bg-overlay/40"
	>
		<div class="flex h-full flex-col border-l border-border-strong bg-surface shadow-float">
			<div class="flex h-12 shrink-0 items-center gap-2 border-b border-border px-4">
				<span class="inline-flex size-6 items-center justify-center rounded-xs bg-accent text-accent-ink"><Sparkles size={14} strokeWidth={1.75} /></span>
				<span class="text-ui font-medium">Nomi</span>
				<span class="truncate font-mono text-label text-text-3">{agent.model}</span>
				<span class="flex-1"></span>
				<IconButton icon={History} label={showHistory ? 'Back to the conversation' : 'What the team asked Nomi'} variant="ghost" aria-pressed={showHistory} onclick={() => (showHistory = !showHistory)} />
				<IconButton icon={X} label="Close" variant="ghost" onclick={() => (ui.agent = false)} />
			</div>

			<div bind:this={scroller} class="min-h-0 flex-1 overflow-y-auto px-5 py-5">
				{#if agent.configured === false}
					<p class="mb-4 rounded-sm bg-warning-bg px-3 py-2.5 text-caption text-warning">Nomi isn’t connected yet. An admin needs to set NOMI_API_URL and a support key from Nomi Admin → Support (NOMI_SUPPORT_KEY) on the desk server.</p>
				{/if}

				{#if showHistory}
					<p class="mb-3 font-mono text-label tracking-label text-text-3 uppercase">What the team asked Nomi</p>
					<ul class="flex flex-col gap-4">
						{#each agent.history as r (r.id)}
							<li class="flex flex-col gap-1.5 border-b border-border pb-4 last:border-0">
								<div class="flex items-center gap-2 text-caption text-text-3"><Person name={memberName(ws, r.memberId)} /><span>· {timeAgo(r.createdAt)}</span>{#if r.inputTokens + r.outputTokens}<span>· {k(r.inputTokens + r.outputTokens)}</span>{/if}</div>
								<p class="text-ui text-text">{r.prompt}</p>
								{#if r.steps.some((s) => s.href)}<p class="text-caption text-text-2">{r.steps.filter((s) => s.href).length} change{r.steps.filter((s) => s.href).length === 1 ? '' : 's'} in the desk</p>{/if}
								<p class="line-clamp-3 text-caption whitespace-pre-wrap text-text-2">{r.reply}</p>
							</li>
						{:else}<li class="text-caption text-text-3">Nobody has asked Nomi anything yet.</li>{/each}
					</ul>
				{:else if !agent.turns.length}
					<div class="flex flex-col gap-5">
						<div class="flex flex-col gap-1.5">
							<h2 class="text-heading font-semibold">What should Nomi do?</h2>
							<p class="text-ui leading-normal text-text-2">Nomi plans the week, writes Reel scripts and captions in the team voice, fills @nomibuild rotation slots and puts drafts on the calendar. It uses the Instagram skill pack, never deletes, and never posts anything.</p>
						</div>
						<div class="flex flex-col gap-1.5">
							{#each SUGGESTIONS as s (s)}
								<button type="button" onclick={() => send(s)} disabled={agent.running || agent.configured === false}
									class="rounded-sm border border-border px-3 py-2 text-left text-ui text-text-2 hover:border-border-strong hover:text-text disabled:opacity-50">{s}</button>
							{/each}
						</div>
					</div>
				{:else}
					<div class="flex flex-col gap-6">
						{#each agent.turns as t, i (i)}
							<div class="flex flex-col gap-3">
								<p class="self-end rounded-md bg-surface-2 px-3 py-2 text-ui whitespace-pre-wrap">{t.prompt}</p>
								<div class="flex gap-2.5">
									<span class="mt-0.5 inline-flex size-5 shrink-0 items-center justify-center rounded-xs bg-accent text-accent-ink"><Sparkles size={12} strokeWidth={1.75} /></span>
									<div class="flex min-w-0 flex-1 flex-col gap-2.5">
										{#if t.steps.length}
											<ol class="flex flex-col gap-1">
												{#each t.steps as s, j (j)}
													<li class="flex items-start gap-2 text-caption">
														<span class={['mt-0.5 inline-flex', s.ok ? (s.href ? 'text-accent' : 'text-text-3') : 'text-danger']}>{#if s.ok}<Check size={12} strokeWidth={2} />{:else}<CircleAlert size={12} strokeWidth={2} />{/if}</span>
														<span class={['min-w-0 flex-1', s.href ? 'text-text' : 'text-text-3']}>{s.label}</span>
														{#if s.href}<button type="button" onclick={() => { ui.agent = false; goto(s.href!); }} class="shrink-0 text-text-3 underline decoration-border-strong hover:text-text">Open</button>{/if}
													</li>
												{/each}
											</ol>
										{/if}
										{#if t.status === 'running'}
											<p class="flex items-center gap-2 text-caption text-text-2"><LoaderCircle size={13} strokeWidth={1.75} class="animate-spin" />{t.progress || 'Working on it…'}</p>
										{:else}
											<p class={['text-ui leading-relaxed whitespace-pre-wrap', t.status === 'error' ? 'text-danger' : 'text-text']}>{t.reply}</p>
											{#if t.tokens != null}<p class="font-mono text-label text-text-3">{t.model} · {k(t.tokens)} · counted in Nomi Admin usage</p>{/if}
										{/if}
									</div>
								</div>
							</div>
						{/each}
					</div>
				{/if}
			</div>

			<form class="shrink-0 border-t border-border p-3" onsubmit={(e) => { e.preventDefault(); send(); }}>
				<div class="flex items-end gap-2 rounded-md border border-border-strong bg-surface px-3 py-2 focus-within:border-accent focus-within:shadow-focus">
					<label for="agent-input" class="sr-only">Ask Nomi</label>
					<textarea id="agent-input" bind:this={field} bind:value={input} rows="2" placeholder={agent.running ? 'Nomi is working…' : 'Ask Nomi to plan, write or schedule…'} disabled={agent.configured === false}
						onkeydown={(e) => { if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); send(); } }}
						class="max-h-40 min-h-10 flex-1 resize-none bg-transparent text-ui leading-normal outline-none placeholder:text-text-3"></textarea>
					<button type="submit" aria-label="Send" disabled={!input.trim() || agent.running}
						class="inline-flex size-7 shrink-0 items-center justify-center rounded-sm bg-accent text-accent-ink disabled:bg-surface-2 disabled:text-text-3"><ArrowUp size={15} strokeWidth={2} /></button>
				</div>
				<p class="mt-1.5 px-1 text-label text-text-3">Enter to send · Shift+Enter for a new line · runs on the model set in Nomi Admin</p>
			</form>
		</div>
	</dialog>
{/if}
