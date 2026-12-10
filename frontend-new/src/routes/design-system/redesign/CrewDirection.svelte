<script lang="ts">
	import {
		ArrowUp,
		ArrowUpRight,
		ChevronDown,
		ChevronRight,
		ChevronsUpDown,
		Download,
		Folder,
		Hash,
		Home,
		LayoutGrid,
		MessageCircle,
		Mic,
		Plus,
		Rocket,
		Square,
	} from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import GradientSurface from '$lib/ds/primitives/GradientSurface.svelte';
	import AuraOrb from './AuraOrb.svelte';
	import { CREW_CHANNELS, CREW_PULSE, type ScreenId } from './data';

	type Props = {
		screen: ScreenId;
		streaming: boolean;
		onscreen: (s: ScreenId) => void;
	};
	let { screen, streaming, onscreen }: Props = $props();

	let activeChannel = $state('warung-kopi');
	let kodaOpen = $state(false);
	let danaOpen = $state(false);
	let draft = $state('');
</script>

<div class="flex h-dvh w-full overflow-hidden bg-bg text-text">
	<aside aria-label="Crew channels" class="relative hidden w-72 shrink-0 flex-col border-r border-border-subtle bg-surface-subtle p-3 md:flex">
		<div class="flex items-center gap-2 pb-4">
			<button type="button" class="flex h-10 flex-1 cursor-pointer items-center gap-2.5 rounded-md bg-surface px-2.5 shadow-card transition-press hover:bg-surface-hover">
				<span class="bg-aura inline-flex size-6 shrink-0 items-center justify-center rounded-xs">
					<Mascot agent="nomi" size={16} live />
				</span>
				<span class="min-w-0 flex-1 truncate text-start text-ui font-semibold text-text">Nomi Studio</span>
				<Icon icon={ChevronsUpDown} size={14} />
			</button>
		</div>

		<div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto pb-20">
			{#each CREW_CHANNELS as group (group.group)}
				<div class="flex flex-col gap-1">
					<div class="flex items-center gap-1.5 px-1 pb-1">
						<Icon icon={ChevronDown} size={12} />
						<span
							class={[
								'inline-flex items-center rounded-full px-2.5 py-0.5 text-micro font-semibold',
								group.tone === 'mint' && 'bg-crew-nomi-bg text-crew-nomi-ink',
								group.tone === 'honey' && 'bg-crew-kala-bg text-crew-kala-ink',
								group.tone === 'orchid' && 'bg-crew-supervisor-bg text-crew-supervisor-ink',
								group.tone === 'sky' && 'bg-crew-tara-bg text-crew-tara-ink',
							]}
						>
							{group.group}
						</span>
					</div>

					{#each group.items as item (item.id)}
						<button
							type="button"
							onclick={() => {
								activeChannel = item.id;
								onscreen(item.id === 'warung-kopi' ? 'build' : 'chat');
							}}
							class={[
								'flex w-full cursor-pointer items-center gap-2 rounded-sm px-2.5 py-2 text-start outline-offset-1',
								activeChannel === item.id ? 'bg-surface text-text shadow-card' : 'text-text-2 hover:bg-surface-hover hover:text-text',
							]}
						>
							<span class="inline-flex shrink-0 text-text-3"><Icon icon={Hash} size={13} /></span>
							<span class="shrink-0 text-caption font-medium text-text">{item.name}</span>
							<span class="min-w-0 flex-1 truncate text-micro text-text-3">{item.status}</span>
						</button>
					{/each}
				</div>
			{/each}
		</div>

		<nav aria-label="Floating dock" class="absolute inset-x-3 bottom-3 flex items-center justify-between rounded-xl bg-surface p-1.5 shadow-dialog">
			<button
				type="button"
				aria-label="Home"
				onclick={() => onscreen('home')}
				class={['inline-flex size-10 cursor-pointer items-center justify-center rounded-md transition-press active:scale-95', screen === 'home' ? 'bg-text text-bg' : 'text-text-2 hover:bg-surface-subtle hover:text-text']}
			>
				<Icon icon={Home} size={18} />
			</button>
			<button
				type="button"
				aria-label="Projects and build"
				onclick={() => onscreen('build')}
				class={['inline-flex size-10 cursor-pointer items-center justify-center rounded-md transition-press active:scale-95', screen === 'build' ? 'bg-text text-bg' : 'text-text-2 hover:bg-surface-subtle hover:text-text']}
			>
				<Icon icon={Folder} size={18} />
			</button>
			<button
				type="button"
				aria-label="Crew chat with 3 updates"
				onclick={() => onscreen('chat')}
				class={['relative inline-flex size-10 cursor-pointer items-center justify-center rounded-md transition-press active:scale-95', screen === 'chat' ? 'bg-text text-bg' : 'text-text-2 hover:bg-surface-subtle hover:text-text']}
			>
				<Icon icon={MessageCircle} size={18} />
				<span class="absolute top-1 end-1 inline-flex size-4 items-center justify-center rounded-full bg-crew-tara text-nano font-semibold text-bg tabular-nums">3</span>
			</button>
			<button
				type="button"
				aria-label="All crew"
				class="inline-flex size-10 cursor-pointer items-center justify-center rounded-md text-text-2 transition-press hover:bg-surface-subtle hover:text-text active:scale-95"
			>
				<Icon icon={LayoutGrid} size={18} />
			</button>
		</nav>
	</aside>

	<div class="flex min-h-0 min-w-0 flex-1 flex-col">
		<header class="flex h-12 shrink-0 items-center justify-between gap-3 border-b border-border-subtle px-5">
			<div class="flex min-w-0 items-center gap-2 text-caption">
				<span class="text-text-3">Build</span>
				<span class="text-text-3">/</span>
				<span class="font-semibold text-text">#{activeChannel}</span>
			</div>

			<div class="flex items-center gap-2">
				<div class="flex items-center -space-x-1.5">
					<span class="inline-flex size-6 items-center justify-center rounded-full bg-crew-nomi-bg outline-2 outline-bg"><Mascot agent="nomi" size={16} live /></span>
					<span class="inline-flex size-6 items-center justify-center rounded-full bg-crew-koda-bg outline-2 outline-bg"><Mascot agent="koda" size={16} live /></span>
					<span class="inline-flex size-6 items-center justify-center rounded-full bg-crew-dana-bg outline-2 outline-bg"><Mascot agent="dana" size={16} live /></span>
				</div>
				{#if screen === 'build'}
					<button type="button" class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-full bg-surface px-3 text-caption font-medium text-text-2 shadow-card hover:text-text">
						<Icon icon={Download} size={13} />
						<span>Export</span>
					</button>
					<button type="button" class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-full bg-accent px-3.5 text-caption font-medium text-accent-ink shadow-card transition-press active:scale-97">
						<Icon icon={Rocket} size={13} />
						<span>Publish</span>
					</button>
				{/if}
			</div>
		</header>

		{#if screen === 'home'}
			<main class="min-h-0 flex-1 overflow-y-auto px-6 py-8">
				<div class="mx-auto flex w-full max-w-2xl flex-col gap-8">
					<GradientSurface variant="aura" radius="xl" padding="lg" class="shadow-card">
						<div class="flex flex-col gap-4">
							<div class="flex items-center gap-2.5">
								<Mascot agent="nomi" size={32} live />
								<span class="rounded-full bg-surface px-2.5 py-0.5 text-micro font-medium text-text shadow-card">4 crew members ready</span>
							</div>
							<h1 class="m-0 text-display font-semibold text-balance text-text">Your crew is already moving, Budi.</h1>
							<p class="m-0 max-w-prose text-body text-pretty text-text-2">Jump into any live channel or drop a message below—Nomi routes it to the right specialist automatically.</p>
						</div>
					</GradientSurface>

					<GradientSurface variant="active-ring" radius="xl" padding="none" active={streaming} class="shadow-composer focus-within:shadow-focus">
						<div class="flex flex-col gap-3 px-4 pt-3.5 pb-3">
							<input
								bind:value={draft}
								type="text"
								placeholder="Message your crew… type @Koda, @Dana, or @Sora"
								aria-label="Message crew"
								class="w-full bg-transparent text-phone sm:text-body text-text caret-accent outline-none placeholder:text-text-3"
							/>
							<div class="flex items-center justify-between">
								<div class="flex items-center gap-1.5">
									<button type="button" aria-label="Attach" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full text-text-3 hover:bg-surface-2 hover:text-text"><Icon icon={Plus} size={15} /></button>
									<span class="inline-flex items-center gap-1.5 rounded-full bg-crew-nomi-bg px-2.5 py-1 text-micro font-medium text-crew-nomi-ink">
										<Mascot agent="nomi" size={16} live />
										<span>Auto-route</span>
									</span>
								</div>
								<div class="flex items-center gap-1.5">
									<button type="button" aria-label="Voice" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full text-text-3 hover:bg-surface-2 hover:text-text"><Icon icon={Mic} size={14} /></button>
									<button type="button" aria-label="Send" onclick={() => onscreen('chat')} class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full bg-accent text-accent-ink shadow-card active:scale-95"><Icon icon={ArrowUp} size={15} /></button>
								</div>
							</div>
						</div>
					</GradientSurface>

					<section class="flex flex-col gap-3">
						<h2 class="m-0 text-caption font-medium text-text-3">Crew pulse</h2>
						<div class="grid gap-3 sm:grid-cols-2">
							{#each CREW_PULSE as member (member.agent)}
								<button
									type="button"
									onclick={() => onscreen(member.agent === 'koda' ? 'build' : 'chat')}
									class="flex cursor-pointer items-start gap-3 rounded-lg bg-surface p-4 text-start shadow-card transition-surface hover:shadow-card-hover active:scale-99"
								>
									<span class="inline-flex size-9 shrink-0 items-center justify-center rounded-sm" style="background: var(--crew-{member.agent}-bg)">
										<Mascot agent={member.agent} size={20} live />
									</span>
									<div class="min-w-0 flex-1">
										<div class="flex items-center justify-between gap-2">
											<span class="text-ui font-semibold text-text">{member.name}</span>
											<span class="text-micro text-text-3">{member.channel}</span>
										</div>
										<p class="m-0 mt-0.5 text-caption text-pretty text-text-2">{member.task}</p>
									</div>
								</button>
							{/each}
						</div>
					</section>
				</div>
			</main>
		{:else if screen === 'chat'}
			<main class="flex min-h-0 flex-1 flex-col">
				<div class="min-h-0 flex-1 overflow-y-auto px-6 py-8">
					<div class="mx-auto flex w-full max-w-2xl flex-col gap-7">
						<div class="flex flex-col gap-2">
							<button
								type="button"
								onclick={() => (kodaOpen = !kodaOpen)}
								class="inline-flex w-fit cursor-pointer items-center gap-2 text-caption text-text-3 hover:text-text"
							>
								<Mascot agent="koda" size={20} live />
								<span class="font-medium text-text-2">Koda</span>
								<span class="tabular-nums">worked for 14s</span>
								<Icon icon={kodaOpen ? ChevronDown : ChevronRight} size={13} />
							</button>
							{#if kodaOpen}
								<p class="m-0 border-s border-border-subtle ps-4 text-caption text-text-3">Updated `routes/menu/+page.svelte` and `src/lib/payments/qris.ts` with 15-minute expiry handling.</p>
							{/if}
							<p class="m-0 max-w-prose text-body leading-relaxed text-pretty text-text">
								Found the timezone offset in the QRIS expiry timer—switched it to <span class="font-medium">Asia/Jakarta (WIB)</span> so orders placed after 23:00 don’t expire immediately.
							</p>
						</div>

						<div class="flex flex-col gap-2">
							<button
								type="button"
								onclick={() => (danaOpen = !danaOpen)}
								class="inline-flex w-fit cursor-pointer items-center gap-2 text-caption text-text-3 hover:text-text"
							>
								<Mascot agent="dana" size={20} live />
								<span class="font-medium text-text-2">Dana</span>
								<span class="tabular-nums">checked 14 receipts · 6s</span>
								<Icon icon={danaOpen ? ChevronDown : ChevronRight} size={13} />
							</button>
							{#if danaOpen}
								<p class="m-0 border-s border-border-subtle ps-4 text-caption text-text-3">Cross-checked `bca-sep-2026.pdf` against daily QRIS payouts (0 discrepancies).</p>
							{/if}
							<p class="m-0 max-w-prose text-body leading-relaxed text-pretty text-text">
								All <span class="tabular-nums font-medium">14</span> transfers reconciled at <span class="tabular-nums font-medium">Rp 1.850.000</span>. Ready to ship the updated checkout whenever you say go.
							</p>
						</div>

						<div class="flex items-center justify-between gap-3 rounded-lg bg-surface p-4 shadow-card">
							<div class="flex items-center gap-3">
								<AuraOrb size="sm" active={streaming} />
								<div>
									<p class="m-0 text-ui font-medium text-text">Preview ready · warung-kopi.nomi.build</p>
									<p class="m-0 text-micro text-text-3 tabular-nums">Koda + Dana · deploy #15 · Rp 0 hosting</p>
								</div>
							</div>
							<button
								type="button"
								onclick={() => onscreen('build')}
								class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-full bg-text px-3.5 text-caption font-medium text-bg transition-press active:scale-97"
							>
								<span>Inspect</span>
								<Icon icon={ArrowUpRight} size={13} />
							</button>
						</div>
					</div>
				</div>

				<div class="shrink-0 px-6 pt-2 pb-5">
					<div class="mx-auto w-full max-w-2xl">
						<GradientSurface variant="active-ring" radius="xl" padding="none" active={streaming} class="shadow-composer focus-within:shadow-focus">
							<div class="flex items-center gap-2 px-3.5 py-2.5">
								<button type="button" aria-label="Attach" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full text-text-3 hover:bg-surface-2 hover:text-text"><Icon icon={Plus} size={15} /></button>
								<input bind:value={draft} type="text" placeholder="Reply in #warung-kopi…" aria-label="Reply in channel" class="min-w-0 flex-1 bg-transparent text-phone sm:text-ui text-text outline-none placeholder:text-text-3" />
								<button type="button" aria-label="Voice" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full text-text-3 hover:bg-surface-2 hover:text-text"><Icon icon={Mic} size={14} /></button>
								{#if streaming}
									<button type="button" aria-label="Stop" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full bg-text text-bg"><Icon icon={Square} size={12} /></button>
								{:else}
									<button type="button" aria-label="Send" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full bg-accent text-accent-ink"><Icon icon={ArrowUp} size={15} /></button>
								{/if}
							</div>
						</GradientSurface>
					</div>
				</div>
			</main>
		{:else}
			<main class="flex min-h-0 flex-1 flex-col lg:flex-row">
				<section aria-label="Crew build stream" class="flex min-h-0 flex-col border-border-subtle lg:w-90 lg:shrink-0 lg:border-r">
					<div class="min-h-0 flex-1 space-y-5 overflow-y-auto p-4">
						<div class="flex items-center justify-between rounded-md bg-crew-koda-bg px-3 py-2 text-caption text-crew-koda-ink">
							<span class="flex items-center gap-2 font-medium"><Mascot agent="koda" size={20} live /> Koda is building</span>
							<span class="tabular-nums">3 of 6</span>
						</div>

						<div class="space-y-1.5">
							<p class="m-0 flex items-center gap-1.5 text-caption text-text-3"><Mascot agent="koda" size={16} live /> <strong class="text-text">Koda</strong> · 14s</p>
							<p class="m-0 text-ui leading-relaxed text-pretty text-text">Wired the Warung Kopi menu items to QRIS checkout and added instant pickup time estimates.</p>
						</div>

						<div class="space-y-1.5">
							<p class="m-0 flex items-center gap-1.5 text-caption text-text-3"><Mascot agent="sora" size={16} live /> <strong class="text-text">Sora</strong> · 8s</p>
							<p class="m-0 text-ui leading-relaxed text-pretty text-text">Tuned card spacing and warm coffee photography framing for mobile 390px screens.</p>
						</div>
					</div>

					<div class="shrink-0 p-3">
						<GradientSurface variant="active-ring" radius="lg" padding="none" active={streaming} class="shadow-card">
							<div class="flex items-center gap-2 px-3 py-2">
								<input type="text" placeholder="Steer Koda or Sora…" aria-label="Steer crew" class="min-w-0 flex-1 bg-transparent text-phone sm:text-ui text-text outline-none placeholder:text-text-3" />
								<button type="button" aria-label="Send" class="inline-flex size-8 cursor-pointer items-center justify-center rounded-full bg-accent text-accent-ink"><Icon icon={ArrowUp} size={14} /></button>
							</div>
						</GradientSurface>
					</div>
				</section>

				<section aria-label="Live app canvas" class="bg-aura-subtle flex min-h-0 min-w-0 flex-1 flex-col items-center justify-center overflow-y-auto p-6">
					<div class="flex w-full max-w-sm flex-col gap-4 rounded-xl bg-surface p-6 shadow-dialog">
						<div class="flex items-center justify-between">
							<div class="flex items-center gap-2.5">
								<span class="inline-flex size-9 items-center justify-center rounded-sm bg-crew-nomi-bg font-app text-title font-semibold text-crew-nomi-ink">W</span>
								<div>
									<p class="m-0 text-ui font-semibold text-text">Warung Kopi Bu Siti</p>
									<p class="m-0 text-micro text-text-3">warung-kopi.nomi.build</p>
								</div>
							</div>
							<span class="rounded-full bg-accent-bg px-2.5 py-0.5 text-micro font-medium text-accent">Live preview</span>
						</div>

						<div class="flex flex-col gap-2">
							{#each [
								{ name: 'Es Kopi Susu Gula Aren', price: 'Rp 24.000' },
								{ name: 'Matcha Oat Latte', price: 'Rp 32.000' },
								{ name: 'Croissant Butter Warm', price: 'Rp 28.000' },
							] as row (row.name)}
								<div class="flex items-center justify-between rounded-md bg-surface-subtle px-3.5 py-2.5 text-ui">
									<span class="font-medium text-text">{row.name}</span>
									<span class="text-text-2 tabular-nums">{row.price}</span>
								</div>
							{/each}
						</div>

						<button type="button" class="flex h-10 w-full cursor-pointer items-center justify-between rounded-full bg-text px-4 text-ui font-medium text-bg">
							<span>Checkout with QRIS</span>
							<span class="tabular-nums">Rp 56.000</span>
						</button>
					</div>
				</section>
			</main>
		{/if}
	</div>
</div>
