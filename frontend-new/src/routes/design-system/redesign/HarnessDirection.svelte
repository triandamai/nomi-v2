<script lang="ts">
	import {
		ArrowUp,
		ArrowUpRight,
		BarChart3,
		Bot,
		Check,
		ChevronDown,
		ChevronRight,
		Code2,
		Copy,
		CornerDownRight,
		Download,
		ExternalLink,
		FileCode2,
		GitBranch,
		Image,
		Mic,
		PanelLeft,
		Pencil,
		Plus,
		RotateCcw,
		Search,
		Settings,
		Square,
		Terminal,
		X,
	} from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import GradientSurface from '$lib/ds/primitives/GradientSurface.svelte';
	import AuraOrb from './AuraOrb.svelte';
	import { CODE_PREVIEW, CONTEXT_CHIPS, HARNESS_THREADS, REASONING_STEPS, type ScreenId } from './data';

	type Props = {
		screen: ScreenId;
		streaming: boolean;
		onscreen: (s: ScreenId) => void;
	};
	let { screen, streaming, onscreen }: Props = $props();

	let sidebarOpen = $state(true);
	let workedOpen = $state(false);
	let logsOpen = $state(true);
	let previewTab = $state<'preview' | 'code'>('preview');
	let hoveredChip = $state<string | null>('qris');
	let chips = $state(CONTEXT_CHIPS.map((c) => ({ ...c })));
	let draft = $state('');
	let activeThread = $state(HARNESS_THREADS[0].id);

	function removeChip(id: string) {
		chips = chips.filter((c) => c.id !== id);
		if (hoveredChip === id) hoveredChip = null;
	}
</script>

{#snippet contextComposer(placeholder: string, showPopover: boolean)}
	<div class="relative w-full">
		{#if showPopover && hoveredChip === 'qris'}
			<div class="mb-2.5 w-full max-w-md overflow-hidden rounded-md bg-surface shadow-popover">
				<div class="flex items-center justify-between border-b border-border-subtle px-3.5 py-2">
					<span class="flex items-center gap-2 text-caption font-medium text-text">
						<Icon icon={FileCode2} size={14} />
						<span>{CODE_PREVIEW.file}</span>
					</span>
					<span class="text-micro text-text-3">{CODE_PREVIEW.path}</span>
				</div>
				<div class="flex flex-col py-2 font-mono text-micro leading-code">
					{#each CODE_PREVIEW.lines as line (line.num)}
						<div class={['flex items-center gap-3 px-3.5 py-0.5', line.tone === 'error' && 'bg-danger-bg']}>
							<span class="w-5 shrink-0 text-end text-text-3 tabular-nums">{line.num}</span>
							<span class="min-w-0 flex-1 truncate text-text">{line.code}</span>
							{#if line.badge}<span class="shrink-0 text-danger">{line.badge}</span>{/if}
						</div>
					{/each}
				</div>
				<div class="flex items-center justify-between border-t border-border-subtle bg-surface-subtle px-3.5 py-2">
					<span class="text-micro text-text-3 tabular-nums">{CODE_PREVIEW.linesRange}</span>
					<button
						type="button"
						onclick={() => (hoveredChip = null)}
						class="inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-xs bg-surface px-2.5 text-micro font-medium text-text shadow-card transition-press hover:bg-surface-hover active:scale-97"
					>
						<span>Open</span>
						<Icon icon={ExternalLink} size={12} />
					</button>
				</div>
			</div>
		{/if}

		<GradientSurface variant="active-ring" radius="lg" padding="none" active={streaming} class="shadow-composer focus-within:shadow-focus">
			<div class="flex flex-col gap-3 px-3.5 pt-3 pb-2.5">
				{#if chips.length > 0}
					<div class="flex flex-wrap items-center gap-1.5">
						{#each chips as chip (chip.id)}
							<span
								class={[
									'inline-flex h-7 items-center gap-1.5 rounded-xs bg-surface-subtle ps-2 pe-1 text-micro text-text-2 transition-press',
									hoveredChip === chip.id && 'bg-surface-hover text-text',
								]}
							>
								<button
									type="button"
									onclick={() => (hoveredChip = hoveredChip === chip.id ? null : chip.id)}
									class="inline-flex cursor-pointer items-center gap-1.5 bg-transparent text-inherit outline-none"
								>
									<Icon icon={chip.kind === 'code' ? FileCode2 : chip.kind === 'image' ? Image : GitBranch} size={12} />
									<span class="font-medium">{chip.label}</span>
									{#if chip.meta}<span class="text-text-3 tabular-nums">{chip.meta}</span>{/if}
								</button>
								<button
									type="button"
									aria-label="Remove {chip.label}"
									onclick={() => removeChip(chip.id)}
									class="inline-flex size-5 cursor-pointer items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-text"
								>
									<Icon icon={X} size={12} />
								</button>
							</span>
						{/each}
					</div>
				{/if}

				<textarea
					bind:value={draft}
					rows="1"
					{placeholder}
					aria-label="Prompt input"
					class="w-full resize-none bg-transparent text-phone sm:text-ui text-text caret-accent outline-none placeholder:text-text-3"
				></textarea>

				<div class="flex items-center gap-2">
					<button
						type="button"
						aria-label="Add context"
						class="inline-flex size-8 cursor-pointer items-center justify-center rounded-sm text-text-3 transition-press hover:bg-surface-hover hover:text-text active:scale-95 pointer-coarse:size-11"
					>
						<Icon icon={Plus} size={15} />
					</button>
					<button
						type="button"
						class="inline-flex h-8 min-w-0 cursor-pointer items-center gap-1 rounded-sm px-2 text-caption font-medium text-text-2 transition-press hover:bg-surface-hover hover:text-text"
					>
						<span class="truncate">DeepSeek V4 Flash</span>
						<Icon icon={ChevronDown} size={12} />
					</button>
					<span class="flex-1"></span>
					<span class="inline-flex shrink-0 items-center gap-1.5 text-micro text-text-3 tabular-nums" title="Context window usage">
						<span class="context-ring inline-block size-3.5 rounded-full" aria-hidden="true"></span>
						<span>38%</span>
					</span>
					<button
						type="button"
						aria-label="Record voice"
						class="inline-flex size-8 cursor-pointer items-center justify-center rounded-sm text-text-3 transition-press hover:bg-surface-hover hover:text-text active:scale-95 pointer-coarse:size-11"
					>
						<Icon icon={Mic} size={14} />
					</button>
					{#if streaming}
						<button
							type="button"
							aria-label="Stop response"
							class="inline-flex size-8 cursor-pointer items-center justify-center rounded-sm bg-text text-bg shadow-card transition-press active:scale-95 pointer-coarse:size-11"
						>
							<Icon icon={Square} size={12} />
						</button>
					{:else}
						<button
							type="button"
							aria-label="Send message"
							class="inline-flex size-8 cursor-pointer items-center justify-center rounded-sm bg-text text-bg shadow-card transition-press hover:opacity-90 active:scale-95 pointer-coarse:size-11"
						>
							<Icon icon={ArrowUp} size={15} />
						</button>
					{/if}
				</div>
			</div>
		</GradientSurface>
	</div>
{/snippet}

<div class="flex h-dvh w-full overflow-hidden bg-bg text-text">
	<aside aria-label="Workspace dock" class="flex w-12 shrink-0 flex-col items-center justify-between border-r border-border-subtle bg-surface-subtle py-3">
		<div class="flex flex-col items-center gap-2">
			<button
				type="button"
				aria-label="Home"
				onclick={() => onscreen('home')}
				class={['inline-flex size-9 cursor-pointer items-center justify-center rounded-sm transition-press active:scale-95', screen === 'home' ? 'bg-surface text-text shadow-card' : 'text-text-3 hover:bg-surface-hover hover:text-text']}
			>
				<Icon icon={Bot} size={16} />
			</button>
			<button
				type="button"
				aria-label="Chat threads"
				onclick={() => onscreen('chat')}
				class={['inline-flex size-9 cursor-pointer items-center justify-center rounded-sm transition-press active:scale-95', screen === 'chat' ? 'bg-surface text-text shadow-card' : 'text-text-3 hover:bg-surface-hover hover:text-text']}
			>
				<Icon icon={GitBranch} size={16} />
			</button>
			<button
				type="button"
				aria-label="Build workspace"
				onclick={() => onscreen('build')}
				class={['inline-flex size-9 cursor-pointer items-center justify-center rounded-sm transition-press active:scale-95', screen === 'build' ? 'bg-surface text-text shadow-card' : 'text-text-3 hover:bg-surface-hover hover:text-text']}
			>
				<Icon icon={Code2} size={16} />
			</button>
			<button
				type="button"
				aria-label="Usage"
				class="inline-flex size-9 cursor-pointer items-center justify-center rounded-sm text-text-3 transition-press hover:bg-surface-hover hover:text-text active:scale-95"
			>
				<Icon icon={BarChart3} size={16} />
			</button>
		</div>

		<div class="flex flex-col items-center gap-2.5">
			<span class="inline-flex size-7 items-center justify-center rounded-full border border-accent bg-accent-bg text-micro font-medium text-accent" title="Nomi credits active">N</span>
			<button
				type="button"
				aria-label="Toggle session list"
				onclick={() => (sidebarOpen = !sidebarOpen)}
				class="inline-flex size-9 cursor-pointer items-center justify-center rounded-sm text-text-3 transition-press hover:bg-surface-hover hover:text-text active:scale-95"
			>
				<Icon icon={PanelLeft} size={16} />
			</button>
			<button
				type="button"
				aria-label="Settings"
				class="inline-flex size-9 cursor-pointer items-center justify-center rounded-sm text-text-3 transition-press hover:bg-surface-hover hover:text-text active:scale-95"
			>
				<Icon icon={Settings} size={16} />
			</button>
		</div>
	</aside>

	{#if sidebarOpen}
		<nav aria-label="Threads" class="hidden w-60 shrink-0 flex-col border-r border-border-subtle bg-surface-subtle p-3 md:flex">
			<div class="flex items-center justify-between gap-2 pb-3">
				<span class="flex items-center gap-2 text-ui font-semibold text-text">
					<AuraOrb size="xs" active={streaming} />
					<span>Nomi</span>
				</span>
				<button
					type="button"
					aria-label="New thread"
					onclick={() => onscreen('home')}
					class="inline-flex size-7 cursor-pointer items-center justify-center rounded-xs text-text-3 hover:bg-surface-hover hover:text-text"
				>
					<Icon icon={Plus} size={15} />
				</button>
			</div>

			<label class="mb-3 flex h-8.5 items-center gap-2 rounded-sm bg-surface px-2.5 text-text-3 shadow-card focus-within:shadow-focus">
				<Icon icon={Search} size={13} />
				<input type="search" placeholder="Search threads" aria-label="Search threads" class="min-w-0 flex-1 bg-transparent text-phone sm:text-caption text-text outline-none placeholder:text-text-3" />
			</label>

			<ul class="m-0 flex min-h-0 flex-1 list-none flex-col gap-1 overflow-y-auto p-0">
				{#each HARNESS_THREADS as item (item.id)}
					<li>
						<button
							type="button"
							onclick={() => {
								activeThread = item.id;
								onscreen(item.id === 'warung-checkout' ? 'chat' : 'chat');
							}}
							class={[
								'flex w-full cursor-pointer flex-col gap-1 rounded-sm px-2.5 py-2 text-start outline-offset-1',
								activeThread === item.id ? 'bg-surface shadow-card' : 'hover:bg-surface-hover',
							]}
						>
							<div class="flex items-center gap-2">
								<span class="inline-flex size-4 shrink-0 items-center justify-center rounded-xs bg-crew-nomi-bg text-nano font-semibold text-crew-nomi-ink">
									{item.workspace.slice(0, 2).toUpperCase()}
								</span>
								<span class="min-w-0 flex-1 truncate text-caption font-medium text-text">{item.title}</span>
								<span class="shrink-0 text-micro text-text-3 tabular-nums">{item.time}</span>
							</div>
							<p class="m-0 truncate text-micro text-text-3">{item.preview}</p>
						</button>
					</li>
				{/each}
			</ul>

			<div class="mt-3 flex items-center justify-between border-t border-border-subtle pt-3 text-micro text-text-3">
				<span>Settled</span>
				<span class="tabular-nums">Rp 12.400 · 3 runs</span>
			</div>
		</nav>
	{/if}

	<div class="flex min-h-0 min-w-0 flex-1 flex-col">
		<header class="flex h-12 shrink-0 items-center justify-between gap-3 border-b border-border-subtle px-4">
			<div class="flex min-w-0 items-center gap-2 text-caption">
				<span class="inline-flex size-5 shrink-0 items-center justify-center rounded-xs bg-crew-nomi-bg text-nano font-semibold text-crew-nomi-ink">NI</span>
				<span class="text-text-3">Nomi</span>
				<span class="text-text-3" aria-hidden="true">/</span>
				<span class="truncate font-medium text-text">
					{screen === 'home' ? 'New session' : screen === 'chat' ? 'Warung Kopi Checkout' : 'warung-kopi-menu'}
				</span>
			</div>

			<div class="flex shrink-0 items-center gap-2">
				{#if screen === 'build'}
					<span class="hidden items-center gap-1.5 rounded-full bg-accent-bg px-2.5 py-1 text-micro font-medium text-accent sm:inline-flex">
						<span class="size-1.5 rounded-full bg-accent"></span>
						<span>warung-kopi.nomi.build</span>
					</span>
					<button
						type="button"
						class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-sm bg-surface px-2.5 text-caption font-medium text-text-2 shadow-card transition-press hover:text-text active:scale-97"
					>
						<Icon icon={Download} size={13} />
						<span>Export</span>
					</button>
					<button
						type="button"
						class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-sm bg-text px-3 text-caption font-medium text-bg shadow-card transition-press hover:opacity-90 active:scale-97"
					>
						<span>Publish</span>
					</button>
				{:else}
					<span class="text-micro text-text-3 tabular-nums">DeepSeek V4 Flash · High</span>
				{/if}
			</div>
		</header>

		{#if screen === 'home'}
			<main class="flex min-h-0 flex-1 flex-col items-center justify-center overflow-y-auto px-4 py-10">
				<div class="flex w-full max-w-2xl flex-col items-center gap-6">
					<AuraOrb size="lg" active={streaming} />
					<div class="flex flex-col items-center gap-1.5 text-center">
						<h1 class="m-0 text-display font-semibold text-balance text-text">What are we building, Budi?</h1>
						<p class="m-0 text-ui text-pretty text-text-3">Attach files, hand off to Koda or Dana, or export your repo any time.</p>
					</div>

					{@render contextComposer('Ask anything. @ crew, # files, / commands', true)}

					<ul class="m-0 flex w-full list-none flex-col gap-1.5 p-0">
						{#each [
							{ label: 'Add QRIS checkout & WhatsApp receipt to Warung Kopi Menu', target: 'build' as ScreenId },
							{ label: 'Summarize bca-sep-2026.pdf and flag supplier invoices above Rp 250.000', target: 'chat' as ScreenId },
							{ label: 'Check why auth.spec.ts returns 401 after session refresh', target: 'chat' as ScreenId },
						] as starter (starter.label)}
							<li>
								<button
									type="button"
									onclick={() => onscreen(starter.target)}
									class="flex w-full cursor-pointer items-center gap-2.5 rounded-sm px-3 py-2 text-start text-caption text-text-2 transition-press hover:bg-surface-subtle hover:text-text"
								>
									<Icon icon={CornerDownRight} size={13} />
									<span class="truncate">{starter.label}</span>
								</button>
							</li>
						{/each}
					</ul>
				</div>
			</main>
		{:else if screen === 'chat'}
			<main class="flex min-h-0 flex-1 flex-col">
				<div class="min-h-0 flex-1 overflow-y-auto px-4 py-8">
					<div class="mx-auto flex w-full max-w-2xl flex-col gap-6">
						<div class="flex flex-col items-end gap-1.5">
							<p class="m-0 max-w-prose rounded-lg bg-surface-subtle px-4 py-2.5 text-body text-pretty text-text shadow-card">
								Add QRIS checkout to Warung Kopi Menu and verify the fee rules against bca-sep-2026.pdf.
							</p>
							<div class="flex items-center gap-2 text-micro text-text-3 tabular-nums">
								<span>14:02</span>
								<button type="button" aria-label="Edit message" class="cursor-pointer rounded-xs p-1 hover:bg-surface-hover hover:text-text"><Icon icon={Pencil} size={12} /></button>
								<button type="button" aria-label="Copy message" class="cursor-pointer rounded-xs p-1 hover:bg-surface-hover hover:text-text"><Icon icon={Copy} size={12} /></button>
								<button type="button" aria-label="Retry message" class="cursor-pointer rounded-xs p-1 hover:bg-surface-hover hover:text-text"><Icon icon={RotateCcw} size={12} /></button>
							</div>
						</div>

						<div class="flex items-center gap-3 text-micro text-text-3">
							<span class="h-px flex-1 bg-border-subtle"></span>
							<span>Nomi → Koda · DeepSeek V4 Flash</span>
							<span class="h-px flex-1 bg-border-subtle"></span>
						</div>

						<div class="flex flex-col gap-3">
							<button
								type="button"
								onclick={() => (workedOpen = !workedOpen)}
								class="inline-flex w-fit cursor-pointer items-center gap-1.5 rounded-xs text-caption text-text-3 transition-press hover:text-text"
							>
								<AuraOrb size="xs" active={streaming} />
								<span class="tabular-nums">Worked for 14s</span>
								<Icon icon={workedOpen ? ChevronDown : ChevronRight} size={13} />
							</button>

							{#if workedOpen}
								<div class="flex flex-col gap-2.5 border-s border-border ps-4">
									{#each REASONING_STEPS as step (step.title)}
										<div class="flex flex-col gap-0.5">
											<p class="m-0 text-caption font-medium text-text-2">{step.title}</p>
											<p class="m-0 text-caption text-pretty text-text-3">{step.detail}</p>
										</div>
									{/each}
								</div>
							{/if}

							<p class="m-0 max-w-prose text-body text-pretty text-text">
								Updated <code class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text">src/lib/payments/qris.ts</code> and wired the checkout drawer for Warung Kopi Bu Siti. Tickets under <span class="tabular-nums font-medium">Rp 500.000</span> stay at <span class="tabular-nums">0%</span> MDR; larger corporate catering orders apply <span class="tabular-nums">0.7%</span> automatically.
							</p>

							<div class="flex items-center justify-between gap-3 rounded-md bg-surface px-4 py-3 shadow-card">
								<div class="flex min-w-0 items-center gap-2.5">
									<span class="inline-flex size-6 shrink-0 items-center justify-center rounded-full bg-accent-bg text-accent"><Icon icon={Check} size={13} /></span>
									<div class="min-w-0">
										<p class="m-0 truncate text-ui font-medium text-text">3 files ready for preview</p>
										<p class="m-0 truncate text-micro text-text-3 tabular-nums">qris.ts · +page.svelte · webhook.ts · Rp 1.200 est.</p>
									</div>
								</div>
								<button
									type="button"
									onclick={() => onscreen('build')}
									class="inline-flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-sm bg-text px-3 text-caption font-medium text-bg transition-press hover:opacity-90 active:scale-97"
								>
									<span>Open build</span>
									<Icon icon={ArrowUpRight} size={13} />
								</button>
							</div>
						</div>
					</div>
				</div>

				<div class="shrink-0 px-4 pt-2 pb-4">
					<div class="mx-auto w-full max-w-2xl">
						{@render contextComposer('Follow up or type /deploy…', false)}
					</div>
				</div>
			</main>
		{:else}
			<main class="flex min-h-0 flex-1 flex-col lg:flex-row">
				<section aria-label="Builder thread" class="flex min-h-0 flex-col border-border-subtle lg:w-96 lg:shrink-0 lg:border-r">
					<div class="min-h-0 flex-1 space-y-5 overflow-y-auto p-4">
						<div class="flex items-center gap-2 text-caption text-text-3">
							<Mascot agent="koda" size={20} live />
							<span>Koda · step 3 of 6</span>
							<span class="ms-auto tabular-nums">00:14</span>
						</div>

						<p class="m-0 text-ui leading-relaxed text-pretty text-text">
							Menu route and QRIS invoice handler passed local checks. Preview is live on the right—ready to publish when you confirm.
						</p>

						<div class="flex flex-col gap-3 rounded-md bg-surface p-4 shadow-card">
							<div class="flex flex-col gap-1">
								<p class="m-0 text-ui font-medium text-text">Publish to warung-kopi.nomi.build?</p>
								<p class="m-0 text-caption text-text-3">Replaces deploy #14. Previous version stays reversible.</p>
							</div>
							<div class="flex items-center gap-2">
								<button type="button" class="inline-flex h-8 cursor-pointer items-center rounded-sm bg-text px-3 text-caption font-medium text-bg transition-press active:scale-97">Publish live</button>
								<button type="button" class="inline-flex h-8 cursor-pointer items-center rounded-sm bg-surface-subtle px-3 text-caption font-medium text-text-2 hover:text-text">Inspect diff</button>
							</div>
						</div>
					</div>

					<div class="shrink-0 p-3">
						{@render contextComposer('Ask Koda to adjust layout or pricing…', false)}
					</div>
				</section>

				<section aria-label="Live preview" class="flex min-h-0 min-w-0 flex-1 flex-col bg-surface-subtle">
					<div class="flex items-center justify-between border-b border-border-subtle px-4 py-2">
						<div class="flex items-center gap-1">
							<button
								type="button"
								onclick={() => (previewTab = 'preview')}
								class={['h-7 cursor-pointer rounded-xs px-2.5 text-caption font-medium transition-press', previewTab === 'preview' ? 'bg-surface text-text shadow-card' : 'text-text-3 hover:text-text']}
							>
								Preview
							</button>
							<button
								type="button"
								onclick={() => (previewTab = 'code')}
								class={['h-7 cursor-pointer rounded-xs px-2.5 text-caption font-medium transition-press', previewTab === 'code' ? 'bg-surface text-text shadow-card' : 'text-text-3 hover:text-text']}
							>
								Diff (3)
							</button>
						</div>
						<button
							type="button"
							onclick={() => (logsOpen = !logsOpen)}
							class="inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-xs px-2 text-micro text-text-3 hover:bg-surface hover:text-text"
						>
							<Icon icon={Terminal} size={13} />
							<span class="tabular-nums">Logs · 2.4s</span>
						</button>
					</div>

					<div class="min-h-0 flex-1 overflow-y-auto p-6">
						{#if previewTab === 'preview'}
							<div class="mx-auto flex w-full max-w-md flex-col gap-4 rounded-xl bg-surface p-6 shadow-dialog">
								<div class="flex items-center justify-between">
									<div>
										<h2 class="m-0 text-heading font-semibold text-text">Warung Kopi Bu Siti</h2>
										<p class="m-0 text-caption text-text-3">Pre-order · Pickup 10 mins</p>
									</div>
									<span class="rounded-full bg-accent-bg px-2.5 py-0.5 text-micro font-medium text-accent">Open</span>
								</div>
								<div class="flex flex-col gap-2">
									{#each [
										{ name: 'Es Kopi Susu Gula Aren', price: 'Rp 24.000', tag: 'Best seller' },
										{ name: 'Matcha Oat Latte', price: 'Rp 32.000', tag: 'Iced' },
										{ name: 'Croissant Butter', price: 'Rp 28.000', tag: 'Warm' },
									] as drink (drink.name)}
										<div class="flex items-center justify-between rounded-md bg-surface-subtle px-3.5 py-3">
											<div>
												<p class="m-0 text-ui font-medium text-text">{drink.name}</p>
												<p class="m-0 text-micro text-text-3">{drink.tag}</p>
											</div>
											<span class="text-ui font-medium text-text tabular-nums">{drink.price}</span>
										</div>
									{/each}
								</div>
								<button type="button" class="flex h-10 w-full cursor-pointer items-center justify-between rounded-sm bg-accent px-4 text-ui font-medium text-accent-ink">
									<span>Pay with QRIS</span>
									<span class="tabular-nums">Rp 56.000</span>
								</button>
							</div>
						{:else}
							<div class="mx-auto max-w-2xl overflow-hidden rounded-md bg-surface shadow-card">
								<div class="border-b border-border-subtle px-4 py-2.5 font-mono text-micro text-text-2">src/lib/payments/qris.ts</div>
								<pre class="m-0 overflow-x-auto p-4 font-mono text-caption leading-code text-text"><code>+ export async function createInvoice(order: Order) &#123;
+   const amount = sumOrderItems(order.items);
+   const fee = amount &gt; 500_000 ? Math.round(amount * 0.007) : 0;
+   return gateway.qris(&#123; amount: amount + fee, expiresIn: '15m' &#125;);
+ &#125;</code></pre>
							</div>
						{/if}
					</div>

					{#if logsOpen}
						<div class="shrink-0 border-t border-border-subtle bg-surface px-4 py-2.5">
							<div class="flex items-center gap-4 text-micro text-text-3 tabular-nums">
								<span class="inline-flex items-center gap-1.5 font-medium text-accent"><Icon icon={Check} size={12} /> Build passed in 2.4s</span>
								<span>svelte-check · 0 errors</span>
								<span>QRIS sandbox · 200 OK</span>
							</div>
						</div>
					{/if}
				</section>
			</main>
		{/if}
	</div>
</div>

<style>
	.context-ring {
		background: conic-gradient(var(--nm-accent) 0% 38%, var(--nm-border-strong) 38% 100%);
		mask: radial-gradient(circle, transparent 48%, black 52%);
	}
</style>
