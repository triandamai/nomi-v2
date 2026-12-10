<script lang="ts">
	import {
		AlertTriangle,
		ArrowRight,
		ArrowUp,
		Calendar,
		Check,
		ChevronDown,
		ChevronUp,
		Copy,
		CornerDownRight,
		FileText,
		FolderKanban,
		Globe,
		Home,
		Inbox,
		Layers,
		Lightbulb,
		MessageSquare,
		Mic,
		Play,
		Plus,
		RotateCcw,
		SlidersHorizontal,
		Square,
		ThumbsDown,
		ThumbsUp,
	} from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import GradientSurface from '$lib/ds/primitives/GradientSurface.svelte';
	import AuraOrb from './AuraOrb.svelte';
	import { BUILD_LOGS, BUILD_NODES, REASONING_SOURCES, REASONING_STEPS, STUDIO_PENDING, STUDIO_RECENT, type ScreenId } from './data';

	type Props = {
		screen: ScreenId;
		streaming: boolean;
		onscreen: (s: ScreenId) => void;
	};
	let { screen, streaming, onscreen }: Props = $props();

	let reasoningOpen = $state(true);
	let logsTab = $state<'input' | 'output'>('output');
	let draft = $state('');
</script>

<div class="flex h-dvh w-full overflow-hidden bg-bg text-text">
	<aside aria-label="Primary navigation" class="flex w-12 shrink-0 flex-col items-center justify-between border-r border-border-subtle bg-bg py-3">
		<div class="flex flex-col items-center gap-2">
			<button
				type="button"
				aria-label="Home"
				onclick={() => onscreen('home')}
				class={['inline-flex size-9 cursor-pointer items-center justify-center rounded-sm transition-press active:scale-95', screen === 'home' ? 'bg-surface-2 text-text' : 'text-text-3 hover:bg-surface-subtle hover:text-text']}
			>
				<Icon icon={Home} size={16} />
			</button>
			<button
				type="button"
				aria-label="Chat"
				onclick={() => onscreen('chat')}
				class={['inline-flex size-9 cursor-pointer items-center justify-center rounded-sm transition-press active:scale-95', screen === 'chat' ? 'bg-surface-2 text-text' : 'text-text-3 hover:bg-surface-subtle hover:text-text']}
			>
				<Icon icon={MessageSquare} size={16} />
			</button>
			<button
				type="button"
				aria-label="Build canvas"
				onclick={() => onscreen('build')}
				class={['inline-flex size-9 cursor-pointer items-center justify-center rounded-sm transition-press active:scale-95', screen === 'build' ? 'bg-surface-2 text-text' : 'text-text-3 hover:bg-surface-subtle hover:text-text']}
			>
				<Icon icon={Layers} size={16} />
			</button>
			<button
				type="button"
				aria-label="Projects"
				class="inline-flex size-9 cursor-pointer items-center justify-center rounded-sm text-text-3 transition-press hover:bg-surface-subtle hover:text-text active:scale-95"
			>
				<Icon icon={FolderKanban} size={16} />
			</button>
			<button
				type="button"
				aria-label="Inbox"
				class="inline-flex size-9 cursor-pointer items-center justify-center rounded-sm text-text-3 transition-press hover:bg-surface-subtle hover:text-text active:scale-95"
			>
				<Icon icon={Inbox} size={16} />
			</button>
		</div>

		<span class="inline-flex size-7 items-center justify-center rounded-full bg-surface-2 text-micro font-medium text-text-2">BS</span>
	</aside>

	{#if screen === 'home'}
		<main class="min-h-0 min-w-0 flex-1 overflow-y-auto">
			<div class="bg-aura-subtle px-6 pt-10 pb-12 sm:px-12">
				<div class="mx-auto flex w-full max-w-2xl flex-col gap-6">
					<div class="flex items-center gap-2 text-caption text-text-2">
						<AuraOrb size="xs" active={streaming} />
						<span class="font-medium text-text">Personal</span>
						<span class="text-text-3">/</span>
						<span>Warung Kopi Bu Siti</span>
					</div>

					<div class="flex flex-col gap-1.5">
						<h1 class="m-0 text-hero font-semibold text-balance text-text">Good afternoon, Budi.</h1>
						<p class="m-0 text-body text-pretty text-text-2">Two items need your decision, and Warung Kopi Menu is live.</p>
					</div>

					<GradientSurface variant="active-ring" radius="xl" padding="none" active={streaming} class="shadow-composer focus-within:shadow-focus">
						<div class="flex flex-col gap-3 px-4 pt-3.5 pb-3">
							<div class="flex flex-wrap items-center gap-1.5 text-body text-text">
								<span class="inline-flex items-center gap-1 rounded-xs bg-crew-tara-bg px-2 py-0.5 text-caption font-medium text-crew-tara-ink">
									<Icon icon={FileText} size={12} />
									<span>bca-sep-2026.pdf</span>
								</span>
								<input
									bind:value={draft}
									type="text"
									placeholder="Ask Nomi, check receipts, or build a page…"
									aria-label="Start a task"
									class="min-w-44 flex-1 bg-transparent text-phone sm:text-body text-text caret-accent outline-none placeholder:text-text-3"
								/>
							</div>
							<div class="flex items-center justify-between gap-2">
								<div class="flex items-center gap-1">
									<button type="button" aria-label="Attach file" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full text-text-3 hover:bg-surface-2 hover:text-text"><Icon icon={Plus} size={15} /></button>
									<button type="button" aria-label="Options" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full text-text-3 hover:bg-surface-2 hover:text-text"><Icon icon={SlidersHorizontal} size={14} /></button>
								</div>
								<div class="flex items-center gap-2">
									<span class="text-caption text-text-3">Auto</span>
									<button type="button" aria-label="Voice input" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full text-text-3 hover:bg-surface-2 hover:text-text"><Icon icon={Mic} size={14} /></button>
									<button
										type="button"
										aria-label="Send"
										onclick={() => onscreen('chat')}
										class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full bg-text text-bg transition-press hover:opacity-90 active:scale-95"
									>
										<Icon icon={ArrowUp} size={15} />
									</button>
								</div>
							</div>
						</div>
					</GradientSurface>
				</div>
			</div>

			<div class="mx-auto flex w-full max-w-2xl flex-col gap-10 px-6 py-8 sm:px-12">
				<section class="flex flex-col gap-3">
					<h2 class="m-0 text-caption font-medium text-text-3">Needs your decision</h2>
					<div class="flex flex-col divide-y divide-border-subtle">
						{#each STUDIO_PENDING as item (item.id)}
							<div class="flex items-center gap-3 py-3.5">
								<Mascot agent={item.agent} size={20} live />
								<div class="min-w-0 flex-1">
									<p class="m-0 truncate text-ui font-medium text-text">{item.title}</p>
									<p class="m-0 text-caption text-text-3 tabular-nums">{item.meta}</p>
								</div>
								<button
									type="button"
									onclick={() => onscreen('build')}
									class="inline-flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-full bg-surface px-3 text-caption font-medium text-text shadow-card transition-press hover:bg-surface-subtle active:scale-97"
								>
									<span>{item.action}</span>
									<Icon icon={ArrowRight} size={12} />
								</button>
							</div>
						{/each}
					</div>
				</section>

				<section class="flex flex-col gap-3">
					<h2 class="m-0 text-caption font-medium text-text-3">Recent work</h2>
					<div class="flex flex-col gap-2">
						{#each STUDIO_RECENT as proj (proj.id)}
							<button
								type="button"
								onclick={() => onscreen('build')}
								class="flex w-full cursor-pointer items-center gap-3.5 rounded-lg bg-surface px-4 py-3.5 text-start shadow-card transition-surface hover:shadow-card-hover active:scale-99"
							>
								<span class="inline-flex size-9 shrink-0 items-center justify-center rounded-sm font-app text-title font-semibold" style="background: var(--crew-{proj.tone}-bg); color: var(--crew-{proj.tone}-ink)">
									{proj.initial}
								</span>
								<div class="min-w-0 flex-1">
									<div class="flex items-center gap-2">
										<span class="truncate text-ui font-medium text-text">{proj.name}</span>
										<span class={['rounded-full px-2 py-0.5 text-micro font-medium', proj.status === 'Live' ? 'bg-accent-bg text-accent' : 'bg-warning-bg text-warning']}>{proj.status}</span>
									</div>
									<p class="m-0 truncate text-caption text-text-3">{proj.description}</p>
								</div>
								<span class="hidden text-micro text-text-3 tabular-nums sm:inline">{proj.time}</span>
							</button>
						{/each}
					</div>
				</section>
			</div>
		</main>
	{:else if screen === 'chat'}
		<main class="flex min-h-0 min-w-0 flex-1 flex-col">
			<div class="min-h-0 flex-1 overflow-y-auto px-6 py-5">
				<div class="mx-auto flex w-full max-w-2xl flex-col gap-4">
					<div class="flex justify-end">
						<p class="m-0 max-w-lg rounded-lg bg-surface-subtle px-4 py-2.5 text-ui leading-relaxed text-pretty text-text">
							Update last month’s menu for
							<span class="inline-flex items-center gap-1 rounded-xs bg-crew-tara-bg px-1.5 py-0.5 text-caption font-medium text-crew-tara-ink">
								<Icon icon={Calendar} size={12} />
								<span>Warung Kopi Bu Siti</span>
							</span>
							and verify the QRIS fees from
							<span class="inline-flex items-center gap-1 rounded-xs bg-crew-nomi-bg px-1.5 py-0.5 text-caption font-medium text-crew-nomi-ink">
								<Icon icon={FileText} size={12} />
								<span>bca-sep-2026.pdf</span>
							</span>.
						</p>
					</div>

					<div class="flex flex-col gap-3">
						<button
							type="button"
							onclick={() => (reasoningOpen = !reasoningOpen)}
							class="inline-flex w-fit cursor-pointer items-center gap-2 text-caption font-medium text-text-2 transition-press hover:text-text"
						>
							<AuraOrb size="xs" active={streaming} />
							<span class="tabular-nums">Worked for 13s</span>
							<Icon icon={reasoningOpen ? ChevronUp : ChevronDown} size={14} />
						</button>

						{#if reasoningOpen}
							<div class="flex flex-col gap-2.5 ps-1">
								<div class="flex flex-wrap items-center gap-2">
									<div class="flex items-center gap-2 text-caption text-text-2">
										<Icon icon={Globe} size={14} />
										<span>Checked 3 references</span>
									</div>
									<div class="flex flex-wrap items-center gap-1.5">
										{#each REASONING_SOURCES as src (src.domain)}
											<span class="inline-flex items-center gap-1.5 rounded-full bg-surface-subtle px-2.5 py-0.5 text-micro font-medium text-text-2 shadow-card">
												<span class="size-2 rounded-full bg-crew-tara"></span>
												<span>{src.label}</span>
											</span>
										{/each}
									</div>
								</div>

								<div class="flex flex-col gap-2.5 border-s border-border-subtle ms-2 ps-4">
									{#each REASONING_STEPS as step (step.title)}
										<div class="flex flex-col gap-0.5">
											<p class="m-0 flex items-center gap-2 text-caption font-medium text-text-2">
												<Icon icon={Lightbulb} size={13} />
												<span>{step.title}</span>
											</p>
											<p class="m-0 max-w-prose text-caption leading-normal text-pretty text-text-3">{step.detail}</p>
										</div>
									{/each}
								</div>
							</div>
						{/if}

						<p class="m-0 max-w-prose text-ui leading-relaxed text-pretty text-text">
							Matched <span class="tabular-nums font-medium">14</span> settlements from
							<span class="inline-flex items-center gap-1 rounded-xs bg-crew-tara-bg px-1.5 py-0.5 text-caption font-medium text-crew-tara-ink">bca-sep-2026.pdf</span>.
							Every order under <span class="tabular-nums font-medium">Rp 500.000</span> clears at <span class="tabular-nums">0%</span> MDR, leaving <span class="tabular-nums font-medium">Rp 1.850.000</span> net for this week.
						</p>

						<div class="w-full max-w-md overflow-hidden rounded-lg bg-surface shadow-card">
							<div class="flex flex-col gap-2 p-4">
								<p class="m-0 text-ui font-semibold text-text">Publish QRIS checkout update?</p>
								<p class="m-0 text-caption text-text-2">
									<span class="inline-flex items-center gap-1 rounded-xs bg-crew-tara-bg px-1.5 py-0.5 font-medium text-crew-tara-ink">deploy #15</span>
									updates 3 routes on warung-kopi.nomi.build.
								</p>
								<div class="flex flex-col gap-1.5 pt-1 text-caption">
									<div class="flex items-center justify-between">
										<span class="text-text-3">Estimated run cost</span>
										<span class="font-semibold text-text tabular-nums">Rp 1.200</span>
									</div>
									<div class="flex items-center justify-between">
										<span class="text-text-3">Hosting (Starter)</span>
										<span class="font-medium text-text tabular-nums">Rp 0 · included</span>
									</div>
								</div>
							</div>
							<div class="flex items-center justify-between border-t border-border-subtle px-4 py-2.5">
								<span class="text-micro text-text-3">Drafted 26 Jul 2026</span>
								<div class="flex items-center gap-2">
									<button type="button" onclick={() => onscreen('build')} class="h-7 cursor-pointer rounded-sm px-2.5 text-caption font-medium text-text-2 hover:bg-surface-subtle hover:text-text">Review</button>
									<button type="button" onclick={() => onscreen('build')} class="h-7 cursor-pointer rounded-sm bg-text px-3 text-caption font-medium text-bg transition-press hover:opacity-90 active:scale-97">Publish</button>
								</div>
							</div>
						</div>

						<div class="flex items-center gap-3 text-micro text-text-3">
							<button type="button" aria-label="Copy reply" class="cursor-pointer rounded-xs p-1 hover:bg-surface-subtle hover:text-text"><Icon icon={Copy} size={14} /></button>
							<button type="button" aria-label="Regenerate" class="cursor-pointer rounded-xs p-1 hover:bg-surface-subtle hover:text-text"><Icon icon={RotateCcw} size={14} /></button>
							<button type="button" aria-label="Helpful" class="cursor-pointer rounded-xs p-1 hover:bg-surface-subtle hover:text-text"><Icon icon={ThumbsUp} size={14} /></button>
							<button type="button" aria-label="Not helpful" class="cursor-pointer rounded-xs p-1 hover:bg-surface-subtle hover:text-text"><Icon icon={ThumbsDown} size={14} /></button>
							<span class="tabular-nums">3 records</span>
						</div>

						<div class="flex flex-col gap-1.5 pt-1">
							{#each ['Add automatic WhatsApp pickup reminder', 'Compare this week against August coffee sales'] as next (next)}
								<button type="button" onclick={() => (draft = next)} class="inline-flex w-fit cursor-pointer items-center gap-2 text-caption font-medium text-text-2 transition-press hover:text-text">
									<Icon icon={CornerDownRight} size={13} />
									<span>{next}</span>
								</button>
							{/each}
						</div>
					</div>
				</div>
			</div>

			<div class="shrink-0 px-6 pt-2 pb-5">
				<div class="mx-auto w-full max-w-2xl">
					<GradientSurface variant="active-ring" radius="xl" padding="none" active={streaming} class="shadow-composer focus-within:shadow-focus">
						<div class="flex flex-col gap-2.5 px-4 pt-3 pb-2.5">
							<input
								bind:value={draft}
								type="text"
								placeholder="Reply to Nomi or mention @Koda…"
								aria-label="Reply"
								class="w-full bg-transparent text-phone sm:text-body text-text caret-accent outline-none placeholder:text-text-3"
							/>
							<div class="flex items-center justify-between">
								<div class="flex items-center gap-1">
									<button type="button" aria-label="Attach" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full text-text-3 hover:bg-surface-2 hover:text-text"><Icon icon={Plus} size={15} /></button>
									<button type="button" aria-label="Tools" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full text-text-3 hover:bg-surface-2 hover:text-text"><Icon icon={SlidersHorizontal} size={14} /></button>
								</div>
								<div class="flex items-center gap-2">
									<span class="text-caption text-text-3">Auto</span>
									<button type="button" aria-label="Voice" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full text-text-3 hover:bg-surface-2 hover:text-text"><Icon icon={Mic} size={14} /></button>
									{#if streaming}
										<button type="button" aria-label="Stop" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full bg-text text-bg"><Icon icon={Square} size={12} /></button>
									{:else}
										<button type="button" aria-label="Send" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full bg-text text-bg"><Icon icon={ArrowUp} size={15} /></button>
									{/if}
								</div>
							</div>
						</div>
					</GradientSurface>
				</div>
			</div>
		</main>
	{:else}
		<main class="flex min-h-0 min-w-0 flex-1 flex-col lg:flex-row">
			<section aria-label="Builder assistant" class="flex min-h-0 flex-col border-border-subtle bg-bg lg:w-90 lg:shrink-0 lg:border-r">
				<header class="flex h-12 shrink-0 items-center justify-between border-b border-border-subtle px-4">
					<span class="flex items-center gap-2 text-ui font-medium text-text">
						<AuraOrb size="xs" active={streaming} />
						<span>Assistant</span>
					</span>
					<button type="button" aria-label="New build turn" class="inline-flex size-7 cursor-pointer items-center justify-center rounded-xs text-text-3 hover:bg-surface-subtle hover:text-text">
						<Icon icon={Plus} size={15} />
					</button>
				</header>

				<div class="min-h-0 flex-1 space-y-4 overflow-y-auto p-4 text-ui leading-relaxed">
					<p class="m-0 text-pretty text-text">
						Built 4 connected steps for <strong>Warung Kopi Menu</strong>. Tested with sample orders first so live customer data stays untouched.
					</p>
					<ol class="m-0 space-y-2 ps-4 text-caption text-text-2">
						<li><strong>Menu & pre-order</strong> renders 12 drinks with stock badges.</li>
						<li><strong>QRIS verification</strong> clears Rp 56.000 test order in 6ms.</li>
						<li><strong>WhatsApp receipt</strong> queues pickup ETA cleanly.</li>
					</ol>
					<div class="flex flex-col gap-3 rounded-lg bg-surface-subtle p-4 shadow-card">
						<div class="flex flex-col gap-1">
							<p class="m-0 text-ui font-semibold text-text">Run a live test on Warung Kopi?</p>
							<p class="m-0 text-caption text-text-3">Sends 1 real test QRIS checkout (Rp 1.000) and verifies webhook delivery.</p>
						</div>
						<div class="flex items-center gap-2">
							<button type="button" class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-sm bg-text px-3 text-caption font-medium text-bg transition-press active:scale-97">
								<Icon icon={Play} size={12} />
								<span>Run live test</span>
							</button>
							<button type="button" class="inline-flex h-8 cursor-pointer items-center rounded-sm bg-surface px-3 text-caption font-medium text-text-2 shadow-card hover:text-text">Not yet</button>
						</div>
					</div>
				</div>

				<div class="shrink-0 p-3">
					<div class="flex flex-col gap-2 rounded-lg bg-surface-subtle px-3.5 py-2.5 shadow-card focus-within:bg-surface focus-within:shadow-focus">
						<input type="text" placeholder="Ask anything or use / for commands…" aria-label="Builder prompt" class="w-full bg-transparent text-phone sm:text-ui text-text outline-none placeholder:text-text-3" />
						<div class="flex items-center justify-between">
							<button type="button" aria-label="Attach" class="inline-flex size-7 cursor-pointer items-center justify-center rounded-full text-text-3 hover:text-text"><Icon icon={Plus} size={14} /></button>
							<div class="flex items-center gap-2">
								<span class="text-micro text-text-3">Auto</span>
								<button type="button" aria-label="Send" class="inline-flex size-7 cursor-pointer items-center justify-center rounded-full bg-text text-bg"><Icon icon={ArrowUp} size={14} /></button>
							</div>
						</div>
					</div>
				</div>
			</section>

			<section aria-label="Visual build canvas" class="flex min-h-0 min-w-0 flex-1 flex-col">
				<header class="flex h-12 shrink-0 items-center justify-between border-b border-border-subtle bg-bg px-4">
					<div class="flex items-center gap-2 text-caption">
						<span class="text-text-3">Personal</span>
						<span class="text-text-3">/</span>
						<span class="font-medium text-text">Warung Kopi Menu</span>
					</div>
					<div class="flex items-center gap-2">
						<span class="inline-flex items-center gap-1.5 rounded-sm bg-warning-bg px-2.5 py-1 text-micro font-medium text-warning">
							<Icon icon={AlertTriangle} size={12} />
							<span>Needs you</span>
						</span>
						<button type="button" class="inline-flex h-8 cursor-pointer items-center rounded-sm bg-text px-3.5 text-caption font-medium text-bg transition-press hover:opacity-90 active:scale-97">Publish</button>
					</div>
				</header>

				<div class="dot-canvas relative min-h-0 flex-1 overflow-auto p-6">
					<div class="mx-auto grid max-w-3xl gap-4 sm:grid-cols-2">
						{#each BUILD_NODES as node (node.id)}
							<div class="flex flex-col gap-2">
								<span
									class={[
										'w-fit rounded-xs px-2 py-0.5 text-micro font-medium',
										node.groupTone === 'orchid' && 'bg-crew-supervisor-bg text-crew-supervisor-ink',
										node.groupTone === 'sky' && 'bg-crew-tara-bg text-crew-tara-ink',
										node.groupTone === 'mint' && 'bg-crew-nomi-bg text-crew-nomi-ink',
										node.groupTone === 'honey' && 'bg-crew-kala-bg text-crew-kala-ink',
									]}
								>
									{node.group}
								</span>
								<div class="flex flex-col gap-2 rounded-lg bg-surface p-4 shadow-card transition-surface hover:shadow-card-hover">
									<div class="flex items-start justify-between gap-2">
										<div>
											<p class="m-0 text-ui font-semibold text-text">{node.title}</p>
											<p class="m-0 text-micro text-text-3">{node.subtitle}</p>
										</div>
										<span class={['inline-flex size-5 items-center justify-center rounded-xs', node.status === 'done' ? 'bg-accent-bg text-accent' : 'bg-warning-bg text-warning']}>
											<Icon icon={node.status === 'done' ? Check : AlertTriangle} size={12} />
										</span>
									</div>
									<p class="m-0 text-caption text-pretty text-text-2">{node.description}</p>
									<div class="flex items-center gap-3 pt-1 text-micro text-text-3 tabular-nums">
										<span class="font-medium text-text-2">{node.stat}</span>
										<span>{node.duration}</span>
									</div>
								</div>
							</div>
						{/each}
					</div>
				</div>

				<div class="grid shrink-0 border-t border-border-subtle bg-bg md:grid-cols-3">
					<div class="flex flex-col gap-2 border-b border-border-subtle p-3.5 md:border-r md:border-b-0">
						<div class="flex items-center justify-between text-caption">
							<span class="font-medium text-text">Logs</span>
							<span class="rounded-xs bg-surface-subtle px-2 py-0.5 text-micro text-text-3">Sample data</span>
						</div>
						<p class="m-0 flex items-center gap-1.5 text-micro font-medium text-accent tabular-nums">
							<Icon icon={Check} size={12} />
							<span>Success in 2.5s</span>
						</p>
						<div class="flex flex-col gap-1 text-micro tabular-nums">
							<div class="flex justify-between text-text-2"><span>Menu & pre-order</span><span class="text-text-3">2.1s</span></div>
							<div class="flex justify-between text-text-2"><span>QRIS verification</span><span class="text-text-3">6ms</span></div>
							<div class="flex justify-between text-text-2"><span>WhatsApp receipt</span><span class="text-text-3">384ms</span></div>
						</div>
					</div>

					<div class="flex flex-col gap-2 p-3.5 md:col-span-2">
						<div class="flex items-center justify-between gap-2">
							<div class="flex items-center gap-2 text-caption">
								<span class="font-medium text-text">WhatsApp receipt</span>
								<span class="rounded-xs bg-surface-subtle px-2 py-0.5 text-micro text-text-2">Warung Kopi Menu</span>
							</div>
							<div class="flex items-center gap-1 text-micro">
								<button type="button" onclick={() => (logsTab = 'input')} class={['cursor-pointer rounded-xs px-2 py-0.5', logsTab === 'input' ? 'bg-surface-2 font-medium text-text' : 'text-text-3']}>Input</button>
								<button type="button" onclick={() => (logsTab = 'output')} class={['cursor-pointer rounded-xs px-2 py-0.5', logsTab === 'output' ? 'bg-surface-2 font-medium text-text' : 'text-text-3']}>Output</button>
							</div>
						</div>

						<div class="overflow-x-auto">
							<table class="w-full border-collapse text-start text-micro tabular-nums">
								<thead>
									<tr class="border-b border-border-subtle text-text-3">
										<th class="py-1.5 pe-3 text-start font-medium">#</th>
										<th class="py-1.5 pe-3 text-start font-medium">Item</th>
										<th class="py-1.5 pe-3 text-start font-medium">Price</th>
										<th class="py-1.5 pe-3 text-start font-medium">Status</th>
										<th class="py-1.5 text-end font-medium">Updated</th>
									</tr>
								</thead>
								<tbody>
									{#each BUILD_LOGS as row (row.row)}
										<tr class="border-b border-border-subtle last:border-b-0">
											<td class="py-1.5 pe-3 text-text-3">{row.row}</td>
											<td class="py-1.5 pe-3 font-medium text-text">{row.item}</td>
											<td class="py-1.5 pe-3 text-text-2">{row.price}</td>
											<td class="py-1.5 pe-3">
												<span class={['rounded-xs px-1.5 py-0.5 font-medium', row.status === 'Ready' ? 'bg-accent-bg text-accent' : 'bg-warning-bg text-warning']}>{row.status}</span>
											</td>
											<td class="py-1.5 text-end text-text-3">{row.updated}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					</div>
				</div>
			</section>
		</main>
	{/if}
</div>

<style>
	.dot-canvas {
		background-color: var(--nm-surface-subtle);
		background-image: radial-gradient(var(--nm-border-strong) 1px, transparent 1px);
		background-size: 20px 20px;
	}
</style>
