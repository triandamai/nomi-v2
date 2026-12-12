<script lang="ts">
	import { page } from '$app/state';
	import {
		ArrowLeft,
		ArrowRight,
		ArrowUpRight,
		Check,
		Copy,
		Menu,
		Plus,
		Rocket,
		Search,
		X,
	} from '@lucide/svelte';
	import '$lib/ui/tokens.css';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import RadioGroup from '$lib/ui/primitives/RadioGroup.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Card from '$lib/ui/primitives/Card.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Popover from '$lib/ui/primitives/Popover.svelte';
	import Toast, { type ToastEntry } from '$lib/ui/primitives/Toast.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import PromptComposer from '$lib/ui/blocks/PromptComposer.svelte';
	import StarterChips from '$lib/ui/blocks/StarterChips.svelte';
	import CommunityCard from '$lib/ui/blocks/CommunityCard.svelte';
	import CrewRow from '$lib/ui/blocks/CrewRow.svelte';
	import ThinkingTimeline from '$lib/ui/blocks/ThinkingTimeline.svelte';
	import ModelPicker from '$lib/ui/blocks/ModelPicker.svelte';
	import MessageArtifactCard from '$lib/ui/blocks/MessageArtifactCard.svelte';
	import ChatTurn from '$lib/ui/blocks/ChatTurn.svelte';
	import PreviewBar from '$lib/ui/blocks/PreviewBar.svelte';
	import MilestoneCard from '$lib/ui/blocks/MilestoneCard.svelte';
	import BuildConsole from '$lib/ui/blocks/BuildConsole.svelte';
	import OpsPanel from '$lib/ui/blocks/OpsPanel.svelte';
	import ProjectCard from '$lib/ui/blocks/ProjectCard.svelte';
	import AuthCard from '$lib/ui/blocks/AuthCard.svelte';
	import OtpInput from '$lib/ui/blocks/OtpInput.svelte';
	import OnboardingFlow from '$lib/ui/blocks/OnboardingFlow.svelte';
	import SettingsShell from '$lib/ui/blocks/SettingsShell.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import PlanCard from '$lib/ui/blocks/PlanCard.svelte';
	import InboxRow from '$lib/ui/blocks/InboxRow.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import WaitlistForm, { type WaitlistFormCopy, type WaitlistStatus } from '$lib/ui/blocks/WaitlistForm.svelte';
	import PublicShell from '$lib/ui/shells/PublicShell.svelte';
	import MobileTabBar from '$lib/ui/shells/MobileTabBar.svelte';
	import TopBar from '$lib/ui/shells/TopBar.svelte';
	import CommandPalette from '$lib/ui/shells/CommandPalette.svelte';
	import BentoHome from './BentoHome.svelte';
	import SpecimenCard from './SpecimenCard.svelte';
	import { COLOR_GROUPS, DS_NAV, FLAT_PAGES, RADIUS_ITEMS, type DsPageId } from './catalog';

	const initialSection = page.url.searchParams.get('section') as DsPageId | null;
	const initialTheme = page.url.searchParams.get('theme');

	let activePage = $state<DsPageId>(
		initialSection && FLAT_PAGES.some((p) => p.id === initialSection) ? initialSection : 'intro',
	);
	let themeChoice = $state<'system' | 'light' | 'dark'>(
		initialTheme === 'light' || initialTheme === 'dark' ? initialTheme : 'dark',
	);
	let systemPrefersLight = $state(false);
	let searchOpen = $state(false);
	let drawerOpen = $state(false);
	let toasts = $state<ToastEntry[]>([]);
	let toastId = 1;

	let demoInput = $state('Warung Kopi Bu Siti');
	let demoTextarea = $state('Tambahkan struk QRIS otomatis dengan rincian pajak 0%.');
	let demoSelect = $state('id');
	let demoSwitch = $state(true);
	let demoCheck = $state(true);
	let demoRadio = $state('fast');
	let demoSeg = $state('high');
	let demoDialogOpen = $state(false);
	let demoPopoverOpen = $state(false);
	let demoComposerText = $state('');
	let demoWorking = $state(true);
	let demoSettingsTab = $state<'general' | 'profile' | 'workspaces' | 'crew' | 'models' | 'connections' | 'memory' | 'notifications' | 'plan' | 'legal'>('general');
	let demoMobileTab = $state<'home' | 'crew' | 'apps' | 'inbox' | 'settings'>('home');
	let demoOtp = $state('482');
	let demoInboxDone = $state(false);
	let copiedToken = $state('');

	$effect(() => {
		if (typeof window === 'undefined') return;
		const mq = window.matchMedia('(prefers-color-scheme: light)');
		systemPrefersLight = mq.matches;
		const onChange = (e: MediaQueryListEvent) => (systemPrefersLight = e.matches);
		mq.addEventListener('change', onChange);
		return () => mq.removeEventListener('change', onChange);
	});

	const resolvedTheme = $derived<'dark' | 'light'>(
		themeChoice === 'system' ? (systemPrefersLight ? 'light' : 'dark') : themeChoice,
	);

	const currentMeta = $derived(FLAT_PAGES.find((p) => p.id === activePage) ?? FLAT_PAGES[0]);
	const currentIdx = $derived(FLAT_PAGES.findIndex((p) => p.id === activePage));
	const prevPage = $derived(currentIdx > 0 ? FLAT_PAGES[currentIdx - 1] : null);
	const nextPage = $derived(currentIdx >= 0 && currentIdx < FLAT_PAGES.length - 1 ? FLAT_PAGES[currentIdx + 1] : null);

	const commandItems = FLAT_PAGES.map((p) => ({
		id: p.id,
		group: p.group,
		label: p.label,
	}));

	const CREW_LIST: { id: CrewId; name: string; role: string }[] = [
		{ id: 'nomi', name: 'Nomi', role: 'Lead' },
		{ id: 'koda', name: 'Koda', role: 'Builder' },
		{ id: 'dana', name: 'Dana', role: 'Finance' },
		{ id: 'sora', name: 'Sora', role: 'Visual' },
		{ id: 'kala', name: 'Kala', role: 'Schedule' },
		{ id: 'rena', name: 'Rena', role: 'Research' },
	];

	function pushToast(title: string, detail?: string, tone: ToastEntry['tone'] = 'ok') {
		const id = toastId++;
		toasts = [...toasts, { id, title, detail, tone }];
		setTimeout(() => {
			toasts = toasts.filter((t) => t.id !== id);
		}, 2600);
	}

	function go(id: DsPageId) {
		activePage = id;
		drawerOpen = false;
	}

	function copyToken(token: string) {
		const css = `var(${token})`;
		void navigator.clipboard?.writeText(css).catch(() => undefined);
		copiedToken = token;
		pushToast('Copied token', css, 'info');
		setTimeout(() => {
			if (copiedToken === token) copiedToken = '';
		}, 1600);
	}

	function onkeydown(event: KeyboardEvent) {
		if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
			event.preventDefault();
			searchOpen = !searchOpen;
		} else if (event.key === 'Escape') {
			drawerOpen = false;
		}
	}

	const waitlistCopy: WaitlistFormCopy = {
		emailLabel: 'Email',
		emailPlaceholder: 'budi@warungkopi.id',
		moreLabel: 'Ceritain usaha kamu (opsional)',
		typeLabel: 'Usaha kamu',
		types: [
			{ value: '', label: 'Pilih jenis usaha' },
			{ value: 'umkm', label: 'UMKM atau usaha rumahan' },
			{ value: 'company', label: 'Perusahaan atau tim kantor' },
		],
		buildingLabel: 'Mau bikin apa? (opsional)',
		buildingPlaceholder: 'Kasir + stok buat 2 cabang',
		submit: 'Gabung daftar tunggu',
		submitting: 'Lagi nyimpen…',
		note: 'Isinya cuma kabar penting soal rilis.',
		doneTitle: 'Kamu udah gabung daftar tunggu.',
		doneDetail: 'Cek inbox kamu, ada email dari kita. Kita kabarin lagi sebelum 7 Feb 2027.',
		closedTitle: 'Daftar tunggu lagi ditutup.',
		closedDetail: 'Kita lagi ngabarin yang udah daftar duluan.',
		errorDetail: 'Email kamu belum tersimpan. Coba kirim lagi sebentar lagi.',
		offlineDetail: 'Kamu lagi offline. Sambungin internet dulu, terus kirim lagi.',
	};
	const waitlistStates: WaitlistStatus[] = ['idle', 'submitting', 'done', 'closed', 'error', 'offline'];
	let waitlistState = $state<WaitlistStatus>('idle');
</script>

<svelte:head>
	<title>{currentMeta.label} · Nomi Design System</title>
</svelte:head>

<svelte:window {onkeydown} />

{#snippet sidebarContent()}
	<div class="sb-top">
		<button type="button" class="sb-brand" onclick={() => go('intro')}>
			<Mascot agent="nomi" size={32} live mood="idle" />
			<span class="sb-brand-name">Nomi DS</span>
			<span class="sb-ver">v4</span>
		</button>
		<button type="button" class="sb-close-m" aria-label="Close navigation" onclick={() => (drawerOpen = false)}>
			<Icon icon={X} size={16} />
		</button>
	</div>

	<button type="button" class="sb-search" onclick={() => (searchOpen = true)}>
		<Icon icon={Search} size={14} />
		<span>Search</span>
		<kbd>⌘K</kbd>
	</button>

	<nav class="sb-nav" data-nv-scroll aria-label="Design system sections">
		{#each DS_NAV as group (group.group)}
			<div class="sb-group">
				<span class="sb-group-title">{group.group}</span>
				{#each group.items as item (item.id)}
					<button
						type="button"
						class="sb-link"
						data-active={activePage === item.id}
						aria-current={activePage === item.id ? 'page' : undefined}
						onclick={() => go(item.id)}
					>
						{item.label}
					</button>
				{/each}
			</div>
		{/each}
	</nav>

	<div class="sb-foot">
		<div class="sb-theme" role="radiogroup" aria-label="Theme">
			{#each [
				{ id: 'system', label: 'System' },
				{ id: 'light', label: 'Light' },
				{ id: 'dark', label: 'Dark' },
			] as opt (opt.id)}
				<button
					type="button"
					role="radio"
					aria-checked={themeChoice === opt.id}
					class="sb-theme-btn"
					data-active={themeChoice === opt.id}
					onclick={() => (themeChoice = opt.id as 'system' | 'light' | 'dark')}
				>
					{opt.label}
				</button>
			{/each}
		</div>

		<a href="/redesign" class="sb-open-app">
			<span>Open Nomi</span>
			<Icon icon={ArrowUpRight} size={14} />
		</a>
	</div>
{/snippet}

<div class="ds-root" data-nv-root data-theme={resolvedTheme}>
	<a href="#ds-main" class="ds-skip">Skip to content</a>

	<aside class="ds-sidebar" aria-label="Design system sidebar">
		{@render sidebarContent()}
	</aside>

	{#if drawerOpen}
		<div class="ds-drawer-backdrop" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && (drawerOpen = false)}>
			<aside class="ds-drawer" aria-label="Design system navigation">
				{@render sidebarContent()}
			</aside>
		</div>
	{/if}

	<div class="ds-stage-wrap">
		<header class="ds-m-bar">
			<button type="button" class="ds-m-btn" aria-label="Open menu" onclick={() => (drawerOpen = true)}>
				<Icon icon={Menu} size={18} />
			</button>
			<button type="button" class="ds-m-brand" onclick={() => go('intro')}>
				<Mascot agent="nomi" size={20} live={false} />
				<span>{currentMeta.label}</span>
			</button>
			<button type="button" class="ds-m-btn" aria-label="Search" onclick={() => (searchOpen = true)}>
				<Icon icon={Search} size={16} />
			</button>
		</header>

		<main id="ds-main" tabindex="-1" class="ds-main" data-bento={activePage === 'intro'} data-nv-scroll>
			{#if activePage === 'intro'}
				<BentoHome onNavigate={go} />
			{:else}
				<div class="doc-col">
					<header class="doc-head">
						<span class="doc-group">{currentMeta.group}</span>
						<h1>{currentMeta.label}</h1>
					</header>

					{#if activePage === 'mascots'}
						<SpecimenCard
							title="Crew · bare shapes"
							code={`<Mascot agent="nomi" size={96} live mood="happy" />\n<Mascot agent="koda" size={32} live={false} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="mascot-grid">
								{#each CREW_LIST as m (m.id)}
									<div class="mascot-tile">
										<Mascot agent={m.id} size={32} live />
										<span class="mt-name">{m.name}</span>
										<span class="mt-role">{m.role}</span>
									</div>
								{/each}
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Sizes · 16 / 20 / 32 / 96"
							code={`<Mascot agent="nomi" size={16} />\n<Mascot agent="nomi" size={20} />\n<Mascot agent="nomi" size={32} />\n<Mascot agent="nomi" size={96} live />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="row-wrap">
								<Mascot agent="nomi" size={16} live={false} />
								<Mascot agent="nomi" size={20} live={false} />
								<Mascot agent="nomi" size={32} live={false} />
								<Mascot agent="nomi" size={96} live mood="happy" />
							</div>
						</SpecimenCard>
					{:else if activePage === 'colors'}
						{#each COLOR_GROUPS as group (group.title)}
							<section class="color-sec">
								<h2>{group.title}</h2>
								<div class="swatch-grid">
									{#each group.tokens as item (item.token)}
										<button type="button" class="swatch-card" onclick={() => copyToken(item.token)}>
											<span class="swatch-chip" style:background={`var(${item.token})`}></span>
											<span class="swatch-meta">
												<span class="swatch-name">{item.name}</span>
												<span class="swatch-tok">
													{#if copiedToken === item.token}
														<Icon icon={Check} size={12} />
														<span>Copied</span>
													{:else}
														<span>{item.token}</span>
														<Icon icon={Copy} size={12} />
													{/if}
												</span>
											</span>
										</button>
									{/each}
								</div>
							</section>
						{/each}
					{:else if activePage === 'radius-shadow'}
						<SpecimenCard title="Radius scale">
							<div class="radius-grid">
								{#each RADIUS_ITEMS as r (r.label)}
									<div class="rad-tile">
										<span class="rad-box" style:border-radius={`var(${r.token})`}></span>
										<span class="rad-name">{r.label}</span>
										<span class="rad-val">{r.value}</span>
									</div>
								{/each}
							</div>
						</SpecimenCard>

						<SpecimenCard title="Elevation">
							<div class="elev-grid">
								<Card elevation="flat" padding="md">
									<span class="elev-label">Flat</span>
								</Card>
								<Card elevation="panel" padding="md">
									<span class="elev-label">Panel · macOS inset</span>
								</Card>
								<Card elevation="floating" padding="md">
									<span class="elev-label">Floating · Popover</span>
								</Card>
							</div>
						</SpecimenCard>
					{:else if activePage === 'aura'}
						<SpecimenCard
							title="Ambient wash · OKLCH"
							code={`<div data-nv-aura-backdrop></div>\n<div data-nv-aura-halo></div>`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="aura-demo" data-nv-aura-backdrop>
								<span class="aura-demo-halo" data-nv-aura-halo aria-hidden="true"></span>
								<Mascot agent="nomi" size={96} live mood="happy" />
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Streaming composer rim"
							code={`<div data-nv-composer data-active="true">\n  <div data-nv-composer-inner>...</div>\n</div>`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="rim-demo" data-nv-composer data-active="true">
								<div class="rim-demo-inner" data-nv-composer-inner>
									<span>Active conic-gradient in oklab</span>
								</div>
							</div>
						</SpecimenCard>
					{:else if activePage === 'typography'}
						<SpecimenCard title="Scale · Geist Sans & tabular-nums">
							<div class="type-list">
								<div class="type-row">
									<span class="tr-tag">Hero · 34px</span>
									<span class="tr-hero">What are we building, Budi?</span>
								</div>
								<div class="type-row">
									<span class="tr-tag">Heading · 22px</span>
									<span class="tr-h1">Warung Kopi Menu</span>
								</div>
								<div class="type-row">
									<span class="tr-tag">Body · 14.5px</span>
									<span class="tr-body">Bayar cepat pakai QRIS · 0% biaya admin · Rp 249.000/mo</span>
								</div>
								<div class="type-row">
									<span class="tr-tag">Code · Mono</span>
									<code class="tr-code">src/routes/redesign/+page.svelte · +42 -6</code>
								</div>
							</div>
						</SpecimenCard>
					{:else if activePage === 'buttons'}
						<SpecimenCard
							title="Variants"
							code={`<Button variant="primary">Publish</Button>\n<Button variant="secondary">Export repo</Button>\n<Button variant="ghost">Cancel</Button>\n<Button variant="danger">Delete</Button>`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="row-wrap">
								<Button variant="primary">
									<Icon icon={Rocket} size={13} />
									<span>Publish</span>
								</Button>
								<Button variant="secondary"><span>Export repo</span></Button>
								<Button variant="ghost"><span>Cancel</span></Button>
								<Button variant="danger"><span>Delete</span></Button>
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Sizes & icon"
							code={`<Button variant="primary" size="sm">Ask Nomi</Button>\n<Button variant="primary" iconOnly ariaLabel="New chat"><Icon icon={Plus} size={15} /></Button>`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="row-wrap">
								<Button variant="primary" size="sm"><span>Small</span></Button>
								<Button variant="primary" size="md"><span>Medium</span></Button>
								<Button variant="primary" iconOnly ariaLabel="New chat">
									<Icon icon={Plus} size={15} />
								</Button>
								<Button variant="secondary" disabled><span>Disabled</span></Button>
							</div>
						</SpecimenCard>
					{:else if activePage === 'inputs'}
						<SpecimenCard
							title="Fields"
							responsive
							code={`<Input label="Workspace name" bind:value={name} />\n<Textarea label="Prompt" rows={3} />\n<Select label="Language" options={opts} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="col-stack">
								<Input label="Workspace name" bind:value={demoInput} />
								<Input label="Subdomain" value="warung-kopi" error="Already taken by another app" />
								<Textarea label="Initial prompt" bind:value={demoTextarea} rows={2} />
								<Select
									label="Language"
									bind:value={demoSelect}
									options={[
										{ value: 'id', label: 'Bahasa Indonesia' },
										{ value: 'en', label: 'English' },
									]}
								/>
							</div>
						</SpecimenCard>
					{:else if activePage === 'selection'}
						<SpecimenCard
							title="Switch, Checkbox & Segmented"
							code={`<Switch bind:checked label="Workspace memory" />\n<Checkbox bind:checked label="Include SQL seed" />\n<Segmented bind:value options={levels} ariaLabel="Reasoning" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="col-stack">
								<div class="row-wrap">
									<Switch bind:checked={demoSwitch} label="Workspace memory" />
									<Checkbox bind:checked={demoCheck} label="Include SQL seed" />
								</div>
								<Segmented
									bind:value={demoSeg}
									ariaLabel="Reasoning depth"
									options={[
										{ value: 'low', label: 'Low' },
										{ value: 'med', label: 'Medium' },
										{ value: 'high', label: 'High' },
									]}
								/>
								<RadioGroup
									ariaLabel="Deployment speed"
									bind:value={demoRadio}
									options={[
										{ value: 'fast', label: 'Instant sandbox', hint: '~2.2s build on Nomi' },
										{ value: 'prod', label: 'Production release', hint: 'Requires 2 team approvals' },
									]}
								/>
							</div>
						</SpecimenCard>
					{:else if activePage === 'badges-cards'}
						<SpecimenCard
							title="Badges"
							code={`<Badge tone="accent" dot>Live · v3</Badge>\n<Badge tone="warn">Needs you · 1</Badge>\n<Badge tone="danger">Failed</Badge>`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="row-wrap">
								<Badge tone="neutral">Builder</Badge>
								<Badge tone="accent" dot>Live · v3</Badge>
								<Badge tone="warn">Needs you · 1</Badge>
								<Badge tone="danger">Failed</Badge>
								<Badge tone="violet">BYOK</Badge>
							</div>
						</SpecimenCard>

						<SpecimenCard title="Skeleton" code={`<Skeleton shape="line" width="60%" />\n<Skeleton shape="card" height="84px" />`} onCopy={() => pushToast('Copied code', undefined, 'info')}>
							<div class="col-stack">
								<Skeleton shape="line" width="42%" height="14px" />
								<Skeleton shape="line" width="88%" height="12px" />
								<Skeleton shape="card" height="72px" />
							</div>
						</SpecimenCard>
					{:else if activePage === 'overlays'}
						<SpecimenCard
							title="Dialog & Popover (Bottom sheet on Mobile)"
							code={`<Dialog bind:open title="Publish v3">\n  ...\n</Dialog>`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="row-wrap">
								<Button variant="primary" onclick={() => (demoDialogOpen = true)}><span>Open dialog</span></Button>
								<Popover bind:open={demoPopoverOpen} ariaLabel="Quick actions">
									{#snippet trigger()}
										<Button variant="secondary" onclick={() => (demoPopoverOpen = !demoPopoverOpen)}>
											<span>Open popover</span>
										</Button>
									{/snippet}
									{#snippet content()}
										<div class="pop-demo">
											<Button variant="ghost" size="sm" onclick={() => (demoPopoverOpen = false)}><span>Duplicate app</span></Button>
											<Button variant="ghost" size="sm" onclick={() => (demoPopoverOpen = false)}><span>Export ZIP</span></Button>
										</div>
									{/snippet}
								</Popover>
								<Button variant="secondary" onclick={() => pushToast('Published v3', 'Live at warung-kopi.nomi.build')}>
									<span>Fire toast</span>
								</Button>
							</div>
						</SpecimenCard>

						<SpecimenCard title="Toast tones">
							<Toast
								inline
								items={[
									{ id: 't1', title: 'Published Warung Kopi Menu', detail: 'warung-kopi.nomi.build', tone: 'ok' },
									{ id: 't2', title: 'Share link copied', detail: 'Read-only URL ready', tone: 'info' },
								]}
							/>
						</SpecimenCard>
					{:else if activePage === 'prompt-composer'}
						<SpecimenCard
							title="Interactive · Desktop / Tablet / Mobile"
							responsive
							align="stretch"
							code={`<PromptComposer bind:value onsubmit={handleSubmit} />\n<StarterChips items={starters} onpick={pick} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<PromptComposer
									bind:value={demoComposerText}
									onsubmit={({ text }) => pushToast('Prompt sent', text)}
								/>
								<StarterChips
									items={[
										{ label: 'Kasir warung kopi & QRIS', agent: 'koda', prompt: 'Bangun aplikasi kasir QRIS' },
										{ label: 'Rekap mutasi BCA', agent: 'dana', prompt: 'Rekap mutasi BCA bulan ini' },
										{ label: 'Deck promo kopi susu', agent: 'sora', prompt: 'Buat 6 slide deck promo' },
									]}
									onpick={(item) => (demoComposerText = item.prompt)}
								/>
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Community build cards · zero gradient"
							responsive
							align="stretch"
							code={`<CommunityCard name="Kopi Senja POS" author="Budi Santoso" category="E-commerce" thumbnail="/redesign/thumb-kopi-pos.jpg" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="comm-3">
								<CommunityCard name="Kopi Senja POS" author="Budi Santoso" category="E-commerce" thumbnail="/redesign/thumb-kopi-pos.jpg" />
								<CommunityCard name="Kasir & Invoice UMKM" author="Rina Wijaya" category="Business" thumbnail="/redesign/thumb-kasir-invoice.jpg" />
								<CommunityCard name="Bima Studio Portfolio" author="Bima Pratama" category="Portfolio" thumbnail="/redesign/thumb-bima-portfolio.jpg" />
							</div>
						</SpecimenCard>
					{:else if activePage === 'crew-messenger'}
						<SpecimenCard
							title="Direct crew & project rooms"
							responsive
							code={`<CrewRow title="Dana" roleTag="Finance" agent="dana" needsYou preview="Confirm 3 BCA transfers" updated="2m" />\n<CrewRow title="warung-kopi" roleTag="Room" agent="nomi" members={['nomi','koda','dana','sora']} preview="v3 live" updated="5m" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="rail-preview">
								<CrewRow title="Dana" roleTag="Finance" agent="dana" needsYou preview="Confirm 3 BCA transfers before closing" updated="2m" />
								<CrewRow title="warung-kopi" roleTag="Room" agent="nomi" members={['nomi', 'koda', 'dana', 'sora']} unread={2} preview="Koda pushed v3 QRIS receipt" updated="5m" />
								<CrewRow title="Koda" roleTag="Builder" agent="koda" active preview="Preview updated · 0 errors" updated="14m" />
								<CrewRow title="Sora" roleTag="Visual" agent="sora" preview="Matcha Oat Latte promo deck ready" updated="1h" />
							</div>
						</SpecimenCard>
					{:else if activePage === 'thinking-timeline'}
						<SpecimenCard
							title="Live shimmer vs finished"
							responsive
							align="stretch"
							code={`<ThinkingTimeline working defaultOpen steps={steps} />\n<ThinkingTimeline elapsed="4s" defaultOpen steps={steps} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<div class="row-wrap">
									<Button variant="secondary" size="sm" onclick={() => (demoWorking = !demoWorking)}>
										<span>{demoWorking ? 'Show finished' : 'Show live thinking'}</span>
									</Button>
								</div>
								<ThinkingTimeline
									working={demoWorking}
									elapsed="4s"
									defaultOpen
									steps={[
										{ tool: 'Edited', target: 'QrisPromoBanner.svelte', kind: 'edit', added: 42, removed: 6, duration: '1.2s' },
										{
											tool: 'Checking mobile framing & contrast',
											kind: 'think',
											detail: 'Kept headline and CTA scannable at 390px without clipping, and verified WCAG AA contrast over Nomi Aura.',
										},
										{ tool: 'Verified', target: '1280px & 390px checks', kind: 'run', chips: ['1280px desktop', '390px mobile', '0 overflow'] },
									]}
								/>
							</div>
						</SpecimenCard>
					{:else if activePage === 'model-picker'}
						<SpecimenCard
							title="Inline menu & mobile bottom sheet"
							responsive
							code={`<ModelPicker bind:selectedModel bind:selectedThinking />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="row-wrap">
								<ModelPicker inline />
								<ModelPicker />
							</div>
						</SpecimenCard>
					{:else if activePage === 'chat-blocks'}
						<SpecimenCard
							title="Turns & live artifact preview"
							responsive
							align="stretch"
							code={`<ChatTurn sender="user" text="Tambahkan banner QRIS 0% admin" />\n<MessageArtifactCard title="QrisPromoBanner.svelte" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<ChatTurn sender="user" text="Tambahkan banner promo QRIS 0% biaya admin di atas menu kasir." files={['menu-foto.png']} />
								<ChatTurn
									sender="assistant"
									agent="koda"
									speaker="Koda"
									role="Builder"
									elapsed="4s"
									text="Sudah terpasang di bagian atas menu Warung Kopi. Bisa langsung kamu uji di Preview."
									followUps={['Tambahkan tombol bagikan ke WhatsApp']}
									onCopy={() => pushToast('Copied', undefined, 'info')}
								>
									<MessageArtifactCard
										title="QrisPromoBanner.svelte"
										onCopy={() => pushToast('Copied component code', undefined, 'info')}
									/>
								</ChatTurn>
								<MessageArtifactCard kind="project" title="Warung Kopi Menu" />
							</div>
						</SpecimenCard>
					{:else if activePage === 'build-workspace'}
						<SpecimenCard
							title="PreviewBar · Desktop vs Mobile header"
							responsive
							align="stretch"
							code={`<PreviewBar appName="Warung Kopi Menu" version="v3" unpublishedChanges={2} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<PreviewBar onPublish={() => pushToast('Publish dialog', '2 changes ready')} />
						</SpecimenCard>

						<SpecimenCard
							title="Milestone & Build Console"
							responsive
							align="stretch"
							code={`<MilestoneCard version="v3" title="QRIS dynamic receipt & void order" />\n<BuildConsole />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<MilestoneCard />
								<BuildConsole />
							</div>
						</SpecimenCard>
					{:else if activePage === 'ops-projects'}
						<SpecimenCard
							title="ProjectCard"
							responsive
							align="stretch"
							code={`<ProjectCard name="Warung Kopi Menu" url="warung-kopi.nomi.build" summary="Kasir tablet & pre-order QRIS" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<ProjectCard
								name="Warung Kopi Menu"
								url="warung-kopi.nomi.build"
								summary="Kasir tablet & pre-order QRIS untuk Warung Kopi Bu Siti dengan struk digital."
								onExport={() => pushToast('Export repo', 'warung-kopi-menu.zip')}
								onOpen={() => pushToast('Opening workspace', 'Warung Kopi Menu', 'info')}
							/>
						</SpecimenCard>

						<SpecimenCard title="Deployments, Monitor & Database" responsive align="stretch">
							<div class="block-stack">
								<OpsPanel kind="deployments" onRollback={(ver) => pushToast(`Rolled back to ${ver}`)} />
								<OpsPanel kind="monitor" />
								<OpsPanel kind="database" />
							</div>
						</SpecimenCard>
					{:else if activePage === 'auth-onboarding'}
						<SpecimenCard
							title="AuthCard & OtpInput"
							responsive
							align="stretch"
							code={`<AuthCard onsubmit={handleSignIn} />\n<OtpInput bind:value={code} length={6} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<AuthCard onsubmit={({ email }) => pushToast('Signed in', email)} />
								<OtpInput bind:value={demoOtp} oncomplete={(c) => pushToast('Code verified', c)} />
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="OnboardingFlow"
							responsive
							code={`<OnboardingFlow oncomplete={enterWorkspace} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<OnboardingFlow oncomplete={({ workspaceName }) => pushToast('Workspace ready', workspaceName)} />
						</SpecimenCard>
					{:else if activePage === 'settings-plan'}
						<SpecimenCard
							title="Full 10-Section SettingsShell & PlanCard"
							responsive
							align="stretch"
							code={`<SettingsShell bind:active={section}>\n  <SettingRow title="Workspace memory" ... />\n</SettingsShell>`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<SettingsShell bind:active={demoSettingsTab}>
								<PlanCard plan="Starter plan · Rp 249.000/mo" percent={62} resetDate="Resets 1 Oct" />
								<Card padding="none">
									<SettingRow title="Workspace memory" hint="Remember pricing & brand tone across crew.">
										{#snippet control()}
											<Switch bind:checked={demoSwitch} label="Workspace memory" />
										{/snippet}
									</SettingRow>
									<SettingRow title="Usage statement" hint="Per-turn model & credit breakdown.">
										{#snippet control()}
											<Button variant="secondary" size="sm" onclick={() => pushToast('Exported CSV', 'nomi-usage.csv', 'info')}>
												<span>Export CSV</span>
											</Button>
										{/snippet}
									</SettingRow>
								</Card>
							</SettingsShell>
						</SpecimenCard>
					{:else if activePage === 'inbox-states'}
						<SpecimenCard
							title="InboxRow & 5 Honest System States"
							responsive
							align="stretch"
							code={`<InboxRow title="Confirm QRIS fee" detail="Warung Kopi Menu" time="2m" />\n<StateBanner kind="cost" actionLabel="Run build" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<Card padding="none">
									<InboxRow
										title="Konfirmasi 3 transfer BCA tanpa catatan"
										detail="Dana menunggu persetujuan sebelum menutup rekap"
										time="2m"
										agent="dana"
										bind:done={demoInboxDone}
										onOpen={() => pushToast('Opening Dana chat', undefined, 'info')}
									/>
								</Card>
								<StateBanner kind="cost" actionLabel="Continue" onAction={() => pushToast('Build started')} />
								<StateBanner kind="offline" detail="Queued 1 message · syncs automatically when online." />
								<StateBanner kind="error" actionLabel="Retry" onAction={() => pushToast('Retrying upload', undefined, 'info')} />
								<StateBanner kind="loading" />
								<StateBanner kind="empty" actionLabel="Create app" onAction={() => pushToast('New app modal', undefined, 'info')} />
							</div>
						</SpecimenCard>
					{:else if activePage === 'public-waitlist'}
						<SpecimenCard
							title="PublicShell & WaitlistForm"
							responsive
							align="stretch"
							code={`<PublicShell homeHref="/waitlist" homeLabel="Nomi" navLabel="Halaman" nav={[{ label: 'Manifesto', href: '/manifesto' }]}>\n  <WaitlistForm status="idle" copy={copy} labelHidden action="/waitlist?/join" />\n</PublicShell>`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<Segmented options={waitlistStates.map((value) => ({ value, label: value }))} bind:value={waitlistState} ariaLabel="WaitlistForm state" />
								<div class="shell-bar-box">
									<PublicShell homeHref="#public-waitlist" homeLabel="Nomi" navLabel="Halaman" nav={[{ label: 'Manifesto', href: '#public-waitlist' }]}>
										<div style="padding: 24px 20px; max-width: 560px;">
											<WaitlistForm status={waitlistState} copy={waitlistCopy} labelHidden />
										</div>
									</PublicShell>
								</div>
								<WaitlistForm variant="inline" status={waitlistState} copy={waitlistCopy} emailError="Tulis email lengkap, contohnya budi@warungkopi.id" />
							</div>
						</SpecimenCard>
					{:else if activePage === 'shells-mobile'}
						<SpecimenCard
							title="TopBar & MobileTabBar"
							responsive
							align="stretch"
							code={`<TopBar title="Koda" subtitle="DeepSeek V4 Flash · High" showBack />\n<MobileTabBar bind:active={tab} crewBadge={5} inboxBadge={4} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<div class="shell-bar-box">
									<TopBar title="Koda" subtitle="DeepSeek V4 Flash · High" showBack>
										{#snippet leading()}
											<Mascot agent="koda" size={20} live={false} />
										{/snippet}
										{#snippet trailing()}
											<Button variant="primary" size="sm"><span>App</span></Button>
										{/snippet}
									</TopBar>
								</div>
								<div class="shell-bar-box">
									<MobileTabBar bind:active={demoMobileTab} crewBadge={5} inboxBadge={4} />
								</div>
							</div>
						</SpecimenCard>

						<SpecimenCard title="CommandPalette (⌘K)" responsive>
							<CommandPalette
								inline
								items={commandItems.slice(0, 6)}
								onselect={(item) => go(item.id as DsPageId)}
							/>
						</SpecimenCard>
					{/if}

					<footer class="doc-pager">
						{#if prevPage}
							<button type="button" class="pager-btn" onclick={() => go(prevPage.id)}>
								<Icon icon={ArrowLeft} size={14} />
								<span>{prevPage.label}</span>
							</button>
						{:else}
							<span></span>
						{/if}
						{#if nextPage}
							<button type="button" class="pager-btn pager-next" onclick={() => go(nextPage.id)}>
								<span>{nextPage.label}</span>
								<Icon icon={ArrowRight} size={14} />
							</button>
						{/if}
					</footer>
				</div>
			{/if}
		</main>
	</div>

	<Dialog bind:open={demoDialogOpen} title="Publish Warung Kopi Menu · v3">
		<p class="dlg-copy">2 verified changes will go live at warung-kopi.nomi.build with automatic rollback to v2.</p>
		{#snippet footer()}
			<Button variant="ghost" onclick={() => (demoDialogOpen = false)}><span>Cancel</span></Button>
			<Button
				variant="primary"
				onclick={() => {
					demoDialogOpen = false;
					pushToast('Published v3', 'Live at warung-kopi.nomi.build');
				}}
			>
				<span>Publish now</span>
			</Button>
		{/snippet}
	</Dialog>

	<CommandPalette bind:open={searchOpen} items={commandItems} onselect={(item) => go(item.id as DsPageId)} />
	<Toast items={toasts} />
</div>

<style>
	.ds-root {
		display: flex;
		height: 100dvh;
		width: 100%;
		overflow: hidden;
		background: var(--nv-rail);
		color: var(--nv-text);
	}

	.ds-skip {
		position: fixed;
		top: 8px;
		left: 8px;
		z-index: 100;
		padding: 8px 14px;
		border-radius: 9px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 13px;
		font-weight: 600;
		text-decoration: none;
		transform: translateY(-200%);
	}

	.ds-skip:focus-visible {
		transform: translateY(0);
	}

	.ds-sidebar {
		display: flex;
		width: 248px;
		flex-shrink: 0;
		flex-direction: column;
		gap: 12px;
		padding: 14px 12px;
		background: var(--nv-rail);
	}

	.sb-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding-inline: 4px;
	}

	.sb-brand {
		display: inline-flex;
		align-items: center;
		gap: 9px;
		border: 0;
		padding: 0;
		background: transparent;
		color: var(--nv-text);
		cursor: pointer;
	}

	.sb-brand-name {
		font-size: 14.5px;
		font-weight: 600;
		letter-spacing: -0.02em;
	}

	.sb-ver {
		padding: 1px 6px;
		border-radius: 6px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-weight: 600;
	}

	.sb-close-m {
		display: none;
	}

	.sb-search {
		display: flex;
		height: 34px;
		width: 100%;
		align-items: center;
		gap: 8px;
		padding: 0 10px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-3);
		font-size: 12.5px;
		cursor: pointer;
	}

	.sb-search kbd {
		margin-inline-start: auto;
		padding: 1px 5px;
		border-radius: 5px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-family: inherit;
		font-size: 10.5px;
		color: var(--nv-text-3);
	}

	.sb-nav {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 16px;
		overflow-y: auto;
		padding-inline: 2px;
	}

	.sb-group {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.sb-group-title {
		padding: 0 8px 4px;
		font-size: 11px;
		font-weight: 600;
		color: var(--nv-text-3);
	}

	.sb-link {
		display: flex;
		min-height: 30px;
		width: 100%;
		align-items: center;
		padding: 0 9px;
		border-radius: 8px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		text-align: start;
		cursor: pointer;
	}

	@media (hover: hover) {
		.sb-link:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.sb-link[data-active='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 600;
		box-shadow: var(--nv-specular);
	}

	.sb-foot {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding-top: 8px;
		border-top: 1px solid var(--nv-border);
	}

	.sb-theme {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 3px;
		padding: 3px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.sb-theme-btn {
		height: 26px;
		border-radius: 6px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 11.5px;
		font-weight: 500;
		cursor: pointer;
	}

	.sb-theme-btn[data-active='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 600;
	}

	.sb-open-app {
		display: flex;
		height: 34px;
		align-items: center;
		justify-content: center;
		gap: 6px;
		border-radius: 9px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
		text-decoration: none;
	}

	.ds-stage-wrap {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
	}

	.ds-m-bar {
		display: none;
	}

	.ds-main {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
		margin: var(--nv-shell-inset) var(--nv-shell-inset) var(--nv-shell-inset) 0;
		border-radius: var(--nv-r-lg);
		border: 1px solid transparent;
		background: var(--nv-bg);
		box-shadow: var(--nv-panel-shadow);
	}

	.ds-main[data-bento='true'] {
		margin: 0;
		border: 0;
		border-radius: 0;
		box-shadow: none;
		background: var(--nv-rail);
	}

	.doc-col {
		display: flex;
		width: 100%;
		max-width: 920px;
		margin: 0 auto;
		flex-direction: column;
		gap: 28px;
		padding: 36px 32px 56px;
	}

	.doc-head {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding-bottom: 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.doc-group {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-3);
	}

	.doc-head h1 {
		margin: 0;
		font-size: 28px;
		font-weight: 600;
		letter-spacing: -0.025em;
	}

	.row-wrap {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 12px;
	}

	.col-stack,
	.block-stack {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 14px;
	}

	.col-stack {
		max-width: 440px;
	}

	.mascot-grid {
		display: grid;
		width: 100%;
		grid-template-columns: repeat(auto-fit, minmax(110px, 1fr));
		gap: 10px;
	}

	.mascot-tile {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		padding: 16px 10px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.mt-name {
		font-size: 13px;
		font-weight: 600;
	}

	.mt-role {
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.color-sec {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.color-sec h2 {
		margin: 0;
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text-2);
	}

	.swatch-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
		gap: 10px;
	}

	.swatch-card {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 8px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
	}

	.swatch-chip {
		height: 54px;
		width: 100%;
		border-radius: 8px;
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
	}

	.swatch-meta {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding-inline: 2px;
	}

	.swatch-name {
		font-size: 12.5px;
		font-weight: 600;
	}

	.swatch-tok {
		display: inline-flex;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.radius-grid,
	.elev-grid {
		display: grid;
		width: 100%;
		grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
		gap: 12px;
	}

	.rad-tile {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		padding: 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.rad-box {
		width: 48px;
		height: 48px;
		border: 1.5px solid var(--nv-accent);
		background: var(--nv-accent-soft);
	}

	.rad-name {
		font-size: 12.5px;
		font-weight: 600;
	}

	.rad-val {
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.elev-label {
		font-size: 13px;
		font-weight: 500;
	}

	.aura-demo {
		position: relative;
		isolation: isolate;
		display: flex;
		height: 180px;
		width: 100%;
		align-items: center;
		justify-content: center;
		overflow: hidden;
		border-radius: 14px;
	}

	.aura-demo-halo {
		position: absolute;
		width: 180px;
		height: 180px;
		opacity: 0.65;
		z-index: -1;
	}

	.rim-demo {
		width: 100%;
		max-width: 420px;
	}

	.rim-demo-inner {
		padding: 20px;
		text-align: center;
		font-size: 13px;
		color: var(--nv-text-2);
	}

	.type-list {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 16px;
	}

	.type-row {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding-bottom: 14px;
		border-bottom: 1px solid var(--nv-border);
	}

	.type-row:last-child {
		padding-bottom: 0;
		border-bottom: 0;
	}

	.tr-tag {
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.tr-hero {
		font-size: 32px;
		font-weight: 600;
		letter-spacing: -0.03em;
	}

	.tr-h1 {
		font-size: 22px;
		font-weight: 600;
		letter-spacing: -0.02em;
	}

	.tr-body {
		font-size: 14.5px;
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}

	.tr-code {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12.5px;
		color: var(--nv-accent-text);
	}

	.pop-demo {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.comm-3 {
		display: grid;
		width: 100%;
		grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
		gap: 14px;
	}

	.rail-preview {
		display: flex;
		width: 100%;
		max-width: 320px;
		flex-direction: column;
		gap: 4px;
		padding: 10px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.shell-bar-box {
		width: 100%;
		overflow: hidden;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
	}

	.dlg-copy {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.doc-pager {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding-top: 20px;
		border-top: 1px solid var(--nv-border);
	}

	.pager-btn {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		height: 36px;
		padding: 0 13px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
	}

	.pager-next {
		margin-inline-start: auto;
	}

	.ds-drawer-backdrop {
		display: none;
	}

	@media (max-width: 960px) {
		.ds-sidebar {
			display: none;
		}

		.ds-m-bar {
			display: flex;
			height: var(--nv-topbar-h);
			flex-shrink: 0;
			align-items: center;
			justify-content: space-between;
			padding-inline: 10px;
			border-bottom: 1px solid var(--nv-border);
			background: var(--nv-bg);
		}

		.ds-m-btn {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			width: 40px;
			height: 40px;
			border-radius: 9px;
			border: 0;
			background: transparent;
			color: var(--nv-text-2);
			cursor: pointer;
		}

		.ds-m-brand {
			display: inline-flex;
			align-items: center;
			gap: 8px;
			border: 0;
			background: transparent;
			color: var(--nv-text);
			font-size: 14px;
			font-weight: 600;
			cursor: pointer;
		}

		.ds-main {
			margin: 0;
			border: 0;
			border-radius: 0;
			box-shadow: none;
		}

		.doc-col {
			padding: 20px 16px 40px;
			gap: 22px;
		}

		.ds-drawer-backdrop {
			position: fixed;
			inset: 0;
			z-index: 80;
			display: flex;
			background: oklch(0 0 0 / 0.56);
			backdrop-filter: blur(4px);
		}

		.ds-drawer {
			display: flex;
			width: 272px;
			max-width: 84vw;
			height: 100%;
			flex-direction: column;
			gap: 12px;
			padding: 14px 12px max(16px, env(safe-area-inset-bottom, 0px));
			background: var(--nv-rail);
			border-inline-end: 1px solid var(--nv-border-strong);
		}

		.sb-close-m {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			width: 36px;
			height: 36px;
			border-radius: 9px;
			border: 0;
			background: transparent;
			color: var(--nv-text-2);
			cursor: pointer;
		}
	}
</style>
