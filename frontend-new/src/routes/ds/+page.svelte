<script lang="ts">
	import { untrack } from 'svelte';
	import '$lib/ui/scrim.css';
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
	import BuildModePicker from '$lib/ui/blocks/BuildModePicker.svelte';
	import ChoiceMenu from '$lib/ui/blocks/ChoiceMenu.svelte';
	import Toast, { type ToastEntry } from '$lib/ui/primitives/Toast.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import Prose from '$lib/ui/primitives/Prose.svelte';
	import PromptComposer from '$lib/ui/blocks/PromptComposer.svelte';
	import StarterChips from '$lib/ui/blocks/StarterChips.svelte';
	import CommunityCard from '$lib/ui/blocks/CommunityCard.svelte';
	import CrewRow from '$lib/ui/blocks/CrewRow.svelte';
	import ThinkingTimeline from '$lib/ui/blocks/ThinkingTimeline.svelte';
	import ModelPicker from '$lib/ui/blocks/ModelPicker.svelte';
	import FileChip from '$lib/ui/blocks/FileChip.svelte';
	import MessageArtifactCard from '$lib/ui/blocks/MessageArtifactCard.svelte';
	import DataViewCard from '$lib/ui/blocks/DataViewCard.svelte';
	import ChartCard from '$lib/ui/blocks/ChartCard.svelte';
	import ProgressBlock from '$lib/ui/blocks/ProgressBlock.svelte';
	import CodeDiffCard from '$lib/ui/blocks/CodeDiffCard.svelte';
	import ApprovalCard from '$lib/ui/blocks/ApprovalCard.svelte';
	import ClarifyCard from '$lib/ui/blocks/ClarifyCard.svelte';
	import QuestionPanel from '$lib/ui/blocks/QuestionPanel.svelte';
	import { Asking } from '$lib/chat/asking.svelte';
	import PlanRunCard from '$lib/ui/blocks/PlanRunCard.svelte';
	import InteractiveFormCard from '$lib/ui/blocks/InteractiveFormCard.svelte';
	import CanvasPanel from '$lib/ui/blocks/CanvasPanel.svelte';
	import CanvasSaveBar from '$lib/ui/blocks/CanvasSaveBar.svelte';
	import CanvasToolbar from '$lib/ui/blocks/CanvasToolbar.svelte';
	import CrewActionCard from '$lib/ui/blocks/CrewActionCard.svelte';
	import type { CanvasMode } from '$lib/canvas/modes';
	import { demoEditing, demoPart } from '$lib/canvas/panel/demo';
	import MediaBlock from '$lib/ui/blocks/MediaBlock.svelte';
	import RunStateCard from '$lib/ui/blocks/RunStateCard.svelte';
	import ChatTurn from '$lib/ui/blocks/ChatTurn.svelte';
	import PreviewBar from '$lib/ui/blocks/PreviewBar.svelte';
	import PresenceStrip, { type PresenceMember } from '$lib/ui/blocks/PresenceStrip.svelte';
	import PeerCursor from '$lib/ui/blocks/PeerCursor.svelte';
	import MilestoneCard from '$lib/ui/blocks/MilestoneCard.svelte';
	import BuildConsole from '$lib/ui/blocks/BuildConsole.svelte';
	import OpsPanel from '$lib/ui/blocks/OpsPanel.svelte';
	import ProjectCard from '$lib/ui/blocks/ProjectCard.svelte';
	import AuthCard from '$lib/ui/blocks/AuthCard.svelte';
	import OtpInput from '$lib/ui/blocks/OtpInput.svelte';
	import AuthStep from '$lib/ui/blocks/AuthStep.svelte';
	import WorkspacePreview from '$lib/ui/blocks/WorkspacePreview.svelte';
	import ChoiceChips from '$lib/ui/primitives/ChoiceChips.svelte';
	import SettingsShell from '$lib/ui/blocks/SettingsShell.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import PlanCard from '$lib/ui/blocks/PlanCard.svelte';
	import InboxRow from '$lib/ui/blocks/InboxRow.svelte';
	import WorkEntry from '$lib/ui/blocks/WorkEntry.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import WaitlistForm, { type WaitlistFormCopy, type WaitlistStatus } from '$lib/ui/blocks/WaitlistForm.svelte';
	import PublicShell from '$lib/ui/shells/PublicShell.svelte';
	import AuthShell, { type AuthShellMember } from '$lib/ui/shells/AuthShell.svelte';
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
	const dockAsking = new Asking([
		{ title: 'Who will use the cashier?', options: [{ title: 'Just me', recommended: true }, { title: 'Several cashiers', detail: 'Each person gets an account' }] },
		{ title: 'What should it look like?', options: [{ title: 'Warm' }, { title: 'Clean' }, { title: 'Bold' }] },
		{ title: 'How do customers pay?', multiple: true, options: [{ title: 'Cash' }, { title: 'QRIS' }, { title: 'Bank transfer' }] },
	]);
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
	let demoWhen = $state('next');
	let demoBuildMode = $state<'build' | 'plan'>('build');
	let demoApprovalStatus = $state<'pending' | 'approved' | 'rejected' | 'cancelled'>('pending');
	let demoPlanState = $state<'proposed' | 'active' | 'done' | 'stopped'>('proposed');
	let demoCanvasMode = $state<CanvasMode>('select');
	const demoEdits = demoEditing();
	demoEdits.hear(demoPart());
	$effect(() => {
		if (demoEdits.look) untrack(() => demoEdits.setText('Pesan kopi sekarang'));
	});
	let demoReminderDone = $state(false);
	let demoMemoryUndone = $state(false);
	let demoClarifySheet = $state(false);
	let demoKept = $state<(string[] | null)[]>([null]);
	let demoPlanSheet = $state(false);
	let demoComposerText = $state('');
	let demoWorking = $state(true);
	let demoSettingsTab = $state<'general' | 'profile' | 'workspaces' | 'crew' | 'models' | 'connections' | 'memory' | 'notifications' | 'plan' | 'legal'>('general');
	let demoMobileTab = $state<'home' | 'crew' | 'apps' | 'inbox' | 'settings'>('home');
	let demoOtp = $state('482');
	let demoRole = $state('business_owner');
	let demoAuthEmail = $state('budi@warungkopi.id');
	const demoAuthCopy = {
		title: 'Masuk atau buat akun',
		subtitle: 'Kami kirim kode 6 digit ke email kamu. Kalau belum punya akun, kami buatkan sekalian.',
		email: 'Email',
		emailPlaceholder: 'cth. budi@warungkopi.id',
		password: 'Kata sandi',
		submit: 'Lanjutkan dengan email',
		submitting: 'Mengirim kode…',
		or: 'atau',
	};
	const demoGoogle = { label: 'Lanjutkan dengan Google', action: '#', fields: {} };
	const demoAuthCrew: AuthShellMember[] = [
		{ agent: 'koda', name: 'Koda', role: 'Builder' },
		{ agent: 'dana', name: 'Dana', role: 'Keuangan' },
		{ agent: 'kala', name: 'Kala', role: 'Jadwal' },
		{ agent: 'sora', name: 'Sora', role: 'Desain' },
		{ agent: 'rena', name: 'Rena', role: 'Riset' },
	];
	let demoInboxDone = $state(false);
	let demoProseSize = $state<'body' | 'compact'>('body');
	let demoPresenceFollowing = $state<string | null>('sari');
	let demoCursorsActive = $state(true);
	const demoProseHtml = `<h2>Ringkasan menu Warung Kopi Bu Siti</h2><p>Semua item sudah aktif di kasir tablet dengan <strong>QRIS dinamis</strong> dan struk otomatis.</p><ul><li>Harga sudah termasuk PPN 0% UMKM</li><li>Stok harian diperbarui otomatis dari dapur</li></ul><table><thead><tr><th>Menu</th><th>Harga</th><th>Terjual</th></tr></thead><tbody><tr><td>Kopi Susu Gula Aren</td><td>Rp 22.000</td><td>148</td></tr><tr><td>Es Teh Melati</td><td>Rp 12.000</td><td>94</td></tr></tbody></table><pre><code>export const qrisFee = 0;</code></pre>`;
	const demoPresenceMembers: PresenceMember[] = [
		{ id: 'sari', name: 'Sari Wulandari', initials: 'SW', where: 'Code · index.html', tone: 'teal', online: true },
		{ id: 'raka', name: 'Raka Pratama', initials: 'RP', where: 'Preview', tone: 'orange', online: true },
		{ id: 'nadia', name: 'Nadia Putri', initials: 'NP', where: 'Design', tone: 'violet', online: true },
		{ id: 'bima', name: 'Bima Sakti', initials: 'BS', where: 'Code · app.css', tone: 'blue', online: true },
		{ id: 'self', name: 'Mario Prasetyo', initials: 'MP', where: 'Preview', tone: 'plain', online: true, self: true },
	];
	const demoPresenceBannerMembers: PresenceMember[] = demoPresenceMembers.map((member) => ({
		...member,
		name: member.where ? `${member.name} · ${member.where}` : member.name,
		where: undefined,
	}));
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
	<meta name="robots" content="noindex, nofollow" />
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

						<SpecimenCard
							title="Prose · Markdown, code blocks & tabular tables"
							responsive
							align="stretch"
							code={`<Prose html={renderedHtml} size="body" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<div class="row-wrap">
									<Segmented
										ariaLabel="Prose density"
										size="sm"
										options={[
											{ value: 'body', label: 'Body' },
											{ value: 'compact', label: 'Compact' },
										]}
										value={demoProseSize}
										onchange={(next) => (demoProseSize = next as 'body' | 'compact')}
									/>
								</div>
								<div class="prose-demo-box">
									<Prose html={demoProseHtml} size={demoProseSize} />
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
								<ChoiceMenu
									ariaLabel="When Koda picks it up"
									value={demoWhen}
									choices={[
										{ value: 'next', title: 'Next', detail: 'Koda picks it up in the next step' },
										{ value: 'after', title: 'After this', detail: 'Starts once this work is finished' },
									]}
									onpick={(value) => (demoWhen = value)}
								>
									{#snippet trigger()}<span>{demoWhen === 'next' ? 'Next' : 'After this'}</span>{/snippet}
								</ChoiceMenu>
								<BuildModePicker value={demoBuildMode} onchange={(mode) => (demoBuildMode = mode)} />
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
							code={`<ThinkingTimeline working labels={{ working: 'Building the menu page' }} meta="1m 12s" steps={steps} />\n<ThinkingTimeline elapsed="4s" defaultOpen steps={steps} />`}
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
									labels={{ working: 'Building the menu page' }}
									meta={demoWorking ? '1m 12s' : undefined}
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
						<SpecimenCard
							title="Composer file chips"
							responsive
							code={`<FileChip name="bca-sep-2026.pdf" status="uploading" detail="42% · 1,8 of 4,2 MB" progress={0.42} removeLabel="Remove" onremove={remove} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="row-wrap">
								<FileChip name="bca-sep-2026.pdf" status="uploading" detail="42% · 1,8 of 4,2 MB" progress={0.42} removeLabel="Remove" onremove={() => pushToast('Removed bca-sep-2026.pdf', undefined, 'info')} />
								<FileChip name="menu-foto.png" status="ready" detail="PNG · 860 KB" removeLabel="Remove" onremove={() => pushToast('Removed menu-foto.png', undefined, 'info')} />
								<FileChip name="nota-september.heic" status="failed" detail="Upload failed · connection lost" removeLabel="Remove" retryLabel="Retry" onremove={() => pushToast('Removed nota-september.heic', undefined, 'info')} onretry={() => pushToast('Uploading again', undefined, 'info')} />
								<FileChip name="laporan.exe" status="rejected" detail=".exe files can’t be read" removeLabel="Remove" onremove={() => pushToast('Removed laporan.exe', undefined, 'info')} />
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
					{:else if activePage === 'agent-views'}
						<SpecimenCard
							title="Numbers, tables & quick summaries"
							responsive
							align="stretch"
							code={`<DataViewCard kind="comparison" title="Payment options" recommended={0} verdict="QRIS Instant matches your daily cashbook automatically." />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<DataViewCard
									kind="answer"
									label="Sales this week"
									value="Rp 12.450.000"
									detail="Up 14% from last week across 312 QRIS orders."
									tone="positive"
								/>
								<DataViewCard
									kind="table"
									title="Recent QRIS payments"
									source="BCA Merchant · Today"
									columns={['Order', 'Channel', 'Amount']}
									rows={[
										['#1042', 'QRIS Counter', 'Rp 84.000'],
										['#1043', 'Pre-Order', 'Rp 126.000'],
										['#1044', 'QRIS Counter', 'Rp 45.000'],
									]}
								/>
								<DataViewCard
									kind="comparison"
									title="Payment options"
									options={['QRIS Instant', 'Bank Transfer', 'Cash Drawer']}
									comparisonRows={[
										{ label: 'Payout speed', values: ['Same day', 'Next morning', 'Manual'] },
										{ label: 'Digital receipt', values: ['✓', '✓', '—'] },
										{ label: 'Transaction fee', values: ['0.7%', 'Rp 0', 'Rp 0'] },
									]}
									recommended={0}
									verdict="QRIS Instant matches Dana’s daily cashbook automatically."
								/>
								<DataViewCard
									kind="list"
									title="Morning prep checklist"
									listStyle="check"
									items={[
										{ title: 'Restock Arabica beans (2 kg)', detail: 'Supplier Kopi Gayo', meta: 'Rp 360.000', done: true },
										{ title: 'Check QRIS table standees', detail: 'Tables 1–8', done: false },
									]}
								/>
								<DataViewCard
									kind="card"
									eyebrow="Saved"
									title="Oat milk restock"
									subtitle="Paid from Petty Cash"
									highlight={{ label: 'Amount', value: 'Rp 450.000' }}
									fields={[
										{ label: 'Category', value: 'Ingredients' },
										{ label: 'Date', value: '16 Dec 2026' },
										{ label: 'Receipt', value: 'nota-oat.pdf' },
									]}
									actions={[{ label: 'Undo expense', message: 'Delete that expense', variant: 'secondary' }]}
									link={{ label: 'Open cashbook', href: '#ledger' }}
									tone="positive"
									onAction={(msg) => pushToast('Action sent', msg, 'info')}
								/>
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Charts · Bar, Line & Donut with Chart / Table switch"
							responsive
							align="stretch"
							code={`<ChartCard chart="bar" title="Weekly orders by payment" labels={['Mon','Tue','Wed','Thu','Fri']} series={...} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<ChartCard
									chart="bar"
									title="Weekly orders by payment"
									labels={['Mon', 'Tue', 'Wed', 'Thu', 'Fri']}
									series={[
										{ name: 'QRIS', values: [48, 62, 55, 74, 92] },
										{ name: 'Cash', values: [24, 21, 19, 28, 34] },
									]}
								/>
								<ChartCard
									chart="line"
									title="Visitors who placed an order"
									format="percent"
									labels={['Mon', 'Tue', 'Wed', 'Thu', 'Fri']}
									series={[{ name: 'Order rate', values: [3.2, 4.1, 3.8, 5.0, 5.6] }]}
								/>
								<ChartCard
									chart="donut"
									title="Menu sales share"
									labels={['Coffee', 'Non-coffee', 'Pastry', 'Beans']}
									series={[{ name: 'Sales', values: [54, 22, 16, 8] }]}
								/>
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Progress · Checklists, Steps, Schedule & Background Tasks"
							responsive
							align="stretch"
							code={`<ProgressBlock kind="task" agent="dana" title="Checking October BCA statement" status="running" progress={0.68} eta="2 min" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<ProgressBlock
									kind="todo"
									agent="koda"
									title="Koda’s build checklist"
									todoItems={[
										{ text: 'Build QRIS checkout page', state: 'done', openLabel: 'Open QRIS checkout', onopen: () => pushToast('Opened in the preview', undefined, 'info') },
										{ text: 'Connect order history list', state: 'running' },
										{ text: 'Test your app before publishing', state: 'waiting' },
									]}
								/>
								<ProgressBlock
									kind="stepper"
									title="Publishing your storefront"
									steps={[
										{ title: 'Prepare your site', status: 'done' },
										{ title: 'Connect kopikita.id', detail: 'Checking domain link', status: 'current' },
										{ title: 'Publish live', status: 'upcoming' },
									]}
								/>
								<ProgressBlock
									kind="timeline"
									title="Promo launch schedule"
									events={[
										{ at: '08:00', title: 'Menu banner goes live', detail: 'Homepage + table QR' },
										{ at: '12:00', title: 'Midday sales check-in', detail: 'Dana sends summary' },
									]}
								/>
								<ProgressBlock
									kind="task"
									agent="dana"
									title="Checking October BCA bank statement"
									detail="Matching 148 QRIS payments with orders"
									status="running"
									progress={0.68}
									eta="2 min"
								/>
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Files & build activity · Code, Changes & Logs"
							responsive
							align="stretch"
							code={`<CodeDiffCard kind="shell" summary="Publishing your web app" command="npm run build:cf" exitCode={0} output="..." />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<CodeDiffCard
									kind="code"
									file="src/lib/qris.ts"
									language="typescript"
									code={`export function formatIdr(amount: number): string {\n  return new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 }).format(amount);\n}`}
									onCopy={() => pushToast('Copied snippet', undefined, 'info')}
								/>
								<CodeDiffCard
									kind="diff"
									files={[
										{
											path: 'src/routes/checkout/+page.svelte',
											status: 'modified',
											hunks: [
												{
													header: '@@ -12,3 +12,4 @@',
													lines: [
														{ kind: 'context', old: 12, new: 12, text: 'const fee = 0;' },
														{ kind: 'del', old: 13, text: 'const label = "Pay now";' },
														{ kind: 'add', new: 13, text: 'const label = "Pay with QRIS";' },
														{ kind: 'add', new: 14, text: 'const instant = true;' },
													],
												},
											],
										},
										{
											path: 'src/lib/legacy-fee.ts',
											status: 'deleted',
											hunks: [
												{
													header: '@@ -1,1 +0,0 @@',
													lines: [{ kind: 'del', old: 1, text: 'export const LEGACY_FEE = 2500;' }],
												},
											],
										},
									]}
								/>
								<CodeDiffCard
									kind="shell"
									summary="Publishing your web app"
									cwd="frontend-new"
									command="npm run build:cf"
									output={'✓ built in 2.41s\n✓ Cloudflare worker bundle ready'}
									exitCode={0}
									onCopy={() => pushToast('Copied command', undefined, 'info')}
								/>
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Approvals, Quick Questions & Choices"
							responsive
							align="stretch"
							code={`<ApprovalCard agent="tara" title="Send October invoice to Bu Siti" subtitle="Via Gmail" status="pending" />\n<ClarifyCard kind="decision" question="Where should customer receipts go?" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<ApprovalCard
									agent="tara"
									title="Send October invoice to Bu Siti"
									subtitle="Via Gmail"
									status={demoApprovalStatus}
									fields={[
										{ key: 'To', value: 'siti@kopikita.id' },
										{ key: 'Subject', value: 'Invoice #INV-2026-10' },
										{ key: 'Attachment', value: 'INV-2026-10.pdf' },
										{ key: 'Total', value: 'Rp 1.850.000' },
										{ key: 'Reply-To', value: 'billing@warungkopi.id' },
									]}
									onApprove={() => {
										demoApprovalStatus = 'approved';
										pushToast('Approved', 'Tara sent the invoice', 'info');
									}}
									onDeny={() => {
										demoApprovalStatus = 'rejected';
										pushToast('Declined', 'No email was sent', 'info');
									}}
								/>
								<ClarifyCard
									kind="questions"
									agent="dana"
									title="Two quick questions before I make your report"
									questions={[
										{
											topic: 'Question 1',
											title: 'Which dates should I include?',
											other: true,
											options: [
												{ title: 'This month so far', detail: 'Dec 1 – Dec 16', recommended: true },
												{ title: 'Last full month', detail: 'November 2026' },
											],
										},
										{
											topic: 'Question 2',
											title: 'Which sales channels should I count?',
											multiple: true,
											options: [
												{ title: 'QRIS Counter' },
												{ title: 'GrabFood / GoFood' },
												{ title: 'Cash' },
											],
										},
									]}
									onSubmit={() => pushToast('Answers sent', 'Crew is continuing', 'info')}
								/>
								<Card>
									<QuestionPanel
										who={{ agent: 'rena' }}
										question={dockAsking.current}
										step={dockAsking.step}
										total={dockAsking.questions.length}
										picked={dockAsking.picked}
										onpick={(title) => dockAsking.pick(title) && pushToast('Answers sent', undefined, 'info')}
										onback={() => dockAsking.back()}
										onclose={() => pushToast('Questions put aside', undefined, 'info')}
									/>
								</Card>
								<Card>
									<QuestionPanel
										who={{ agent: 'nomi' }}
										question={{ title: 'Usahanya di bidang apa?', options: [{ title: 'Makanan dan minuman' }, { title: 'Toko atau retail' }, { title: 'Jasa' }, { title: 'Lainnya' }] }}
										step={0}
										total={3}
										picked={[]}
										later="Nanti"
										onpick={(title) => pushToast('Answer kept', title, 'info')}
										onback={() => pushToast('Back one question', undefined, 'info')}
										onclose={() => pushToast('Asked again another time', undefined, 'info')}
									/>
								</Card>
								<ClarifyCard
									kind="questions"
									blocking={false}
									name="Koda"
									questions={[
										{
											title: 'How do customers pay?',
											other: true,
											options: [{ title: 'Cash and QRIS', recommended: true }, { title: 'Cash only' }],
										},
									]}
									answers={demoKept}
									onSubmit={(answers) => {
										demoKept = answers;
										return true;
									}}
								/>
								<ClarifyCard
									kind="questions"
									presentation="sheet"
									bind:sheetOpen={demoClarifySheet}
									agent="koda"
									title="Confirm checkout options"
									questions={[
										{
											topic: 'Checkout',
											title: 'Let customers order without signing in?',
											options: [
												{ title: 'Yes, faster checkout', detail: 'Best for counter pickup', recommended: true },
												{ title: 'Ask for phone number', detail: 'Saves loyalty points' },
											],
										},
									]}
									onSubmit={() => pushToast('Answers sent', undefined, 'info')}
								/>
								<ClarifyCard
									kind="decision"
									question="How should customers get their receipt?"
									options={[
										{
											title: 'WhatsApp + web link',
											detail: 'No paper rolls, sent right away.',
											pros: ['Customers keep a copy', 'Easy to re-order'],
											cons: ['Needs phone number'],
											suggested: true,
										},
										{
											title: 'Printed paper receipt',
											detail: 'Standard counter printer.',
											pros: ['No phone number needed'],
											cons: ['Needs paper refills'],
										},
									]}
									onPickDecision={(choice) => pushToast('Choice saved', choice, 'info')}
								/>
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Plans, Quick Forms, Pickers & Restock Cart"
							responsive
							align="stretch"
							code={`<PlanRunCard title="Launch Matcha Oat Latte promo" version={2} state="proposed" steps={...} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<PlanRunCard
									title="Launch Matcha Oat Latte promo"
									version={2}
									state={demoPlanState}
									steps={[
										{ label: 'Design 6-slide promo deck', state: 'done', owner: { agent: 'sora', name: 'Sora' } },
										{ label: 'Add promo banner to checkout screen', state: 'waiting', owner: { agent: 'koda', name: 'Koda' } },
										{ label: 'Schedule Instagram reminder', state: 'waiting', owner: { agent: 'tara', name: 'Tara' }, added: true },
									]}
									onRun={(mode) => {
										demoPlanState = 'active';
										pushToast('Plan started', mode === 'research' ? 'Checking details first' : 'Crew is on it', 'info');
									}}
									onKeepPlanning={() => pushToast('Change plan', 'Tell the crew what to adjust', 'info')}
									onStop={() => {
										demoPlanState = 'stopped';
										pushToast('Plan paused', undefined, 'info');
									}}
								/>
								<PlanRunCard
									title="Weekly restock check"
									version={1}
									state="proposed"
									presentation="sheet"
									bind:sheetOpen={demoPlanSheet}
									steps={[
										{ label: 'Check supplier stock', state: 'waiting', owner: { agent: 'dana', name: 'Dana' } },
										{ label: 'Prepare purchase order', state: 'waiting', owner: { agent: 'tara', name: 'Tara' } },
									]}
									onRun={() => pushToast('Plan started', 'Crew is on it', 'info')}
									onKeepPlanning={() => pushToast('Change plan', undefined, 'info')}
								/>
								<InteractiveFormCard
									kind="form"
									agent="tara"
									title="Store pickup details"
									intro="Fill this once so Nomi can create your counter QR."
									submitLabel="Save details"
									fields={[
										{ key: 'shop', label: 'Shop name', type: 'text', required: true, placeholder: 'e.g. Warung Kopi Kita' },
										{ key: 'open_time', label: 'Opening time', type: 'time', initial: '08:00' },
										{ key: 'payments', label: 'Accepted payments', type: 'multiselect', options: ['QRIS', 'Cash', 'Card'] },
										{ key: 'receipt', label: 'Send digital receipt automatically', type: 'checkbox', initial: true },
									]}
									onSubmitForm={() => pushToast('Details saved', 'Sent to Tara', 'info')}
								/>
								<InteractiveFormCard
									kind="selection"
									agent="dana"
									question="Which monthly costs should I keep tracking?"
									per="month"
									confirmLabel="Track selected"
									items={[
										{ name: 'Online hosting', detail: 'Keeps your shop website live', amount: 'Rp 80.000', numericAmount: 80000 },
										{ name: 'Domain kopikita.id', detail: 'Monthly average', amount: 'Rp 25.000', numericAmount: 25000 },
										{ name: 'Unused stock photos', detail: 'No downloads in 60 days', amount: 'Rp 150.000', numericAmount: 150000 },
									]}
									initialSelected={[true, true, false]}
									onConfirmSelection={(picked) => pushToast('Selection saved', `${picked.length} items tracked`, 'info')}
								/>
								<InteractiveFormCard
									kind="cart"
									title="Weekly café restock"
									store="Sayurbox"
									cartItems={[
										{ name: 'Fresh Whole Milk 1L', detail: 'Pack of 6', quantity: 2, price: 'Rp 240.000', available: true },
										{ name: 'Oat Barista 1L', detail: 'Out of stock today', quantity: 3, price: '—', available: false, swap: 'Soy Barista 1L (Rp 38.000)' },
									]}
									subtotal="Rp 240.000"
									delivery="Rp 15.000"
									total="Rp 255.000"
									note="Prices checked on Sayurbox at 11:20 · Nomi never charges your card."
									checkoutHref="https://sayurbox.com"
								/>
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Canvas Toolbar"
							responsive
							align="stretch"
							code={`<CanvasToolbar mode={canvas.mode} pointing={canvas.pointing} comments={2} onmode={canvas.use} />\n<CanvasToolbar phone mode="select" onmode={canvas.use} onclose={backToChat} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<CanvasToolbar mode={demoCanvasMode} comments={2} enabled={false} onmode={(mode) => (demoCanvasMode = mode)} />
								<CanvasToolbar phone mode={demoCanvasMode} enabled={false} onmode={(mode) => (demoCanvasMode = mode)} />
								<CanvasToolbar mode={demoCanvasMode} pointing="none" enabled={false} onmode={(mode) => (demoCanvasMode = mode)} />
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Canvas Panel & Save Bar"
							responsive
							align="stretch"
							code={`<CanvasPanel editing={canvas.edit} onask={askAboutPart} onclose={() => canvas.use('browse')} />\n<CanvasSaveBar editing={canvas.edit} onsave={() => canvas.edit.save()} />\n<CanvasSaveBar editing={canvas.edit} phone onsave={() => canvas.edit.save()} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<div class="demo-canvas-panel">
									<CanvasPanel editing={demoEdits} enabled={false} onask={() => {}} onclose={() => {}} />
								</div>
								<CanvasSaveBar editing={demoEdits} onsave={() => void demoEdits.save()} />
								<CanvasSaveBar editing={demoEdits} phone onsave={() => void demoEdits.save()} />
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="Reminders, Connections, Sources & Helpful Notices"
							responsive
							align="stretch"
							code={`<CrewActionCard kind="reminder" title="Pay shop electricity token" />\n<RunStateCard kind="failed" title="Couldn’t finish this reply" primaryLabel="Try again" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<CrewActionCard
									kind="reminder"
									title="Pay shop electricity token"
									dueAt="Tomorrow · 09:00"
									recurrence="Monthly"
									done={demoReminderDone}
									onDone={() => {
										demoReminderDone = true;
										pushToast('Marked done', undefined, 'info');
									}}
									onSnooze={() => pushToast('Reminder snoozed', 'We’ll remind you in 1 hour', 'info')}
								/>
								<CrewActionCard
									kind="connect"
									agent="tara"
									service="Google"
									reason="Schedule pickups and draft invoices."
									scopes={['Calendar', 'Gmail']}
									onConnect={() => pushToast('Connecting Google', undefined, 'info')}
								/>
								<CrewActionCard
									kind="boundary"
									title="I can’t send bank transfers for you"
									reason="Money stays with you. Here’s what I can prepare instead:"
									alternatives={[
										{ agent: 'dana', title: 'Prepare the transfer details & QR code', detail: 'Ready to copy into your banking app', message: 'Draft the transfer summary' },
										{ agent: 'tara', title: 'Set a monthly payment reminder', detail: 'Before the 5th of every month', message: 'Remind me on the 5th' },
									]}
									onAlternative={(alt) => pushToast('Option chosen', alt.title, 'info')}
								/>
								<CrewActionCard
									kind="link"
									href="https://kopikita.id/menu"
									host="kopikita.id"
									title="Kopi Kita · Seasonal Menu & Pre-Order"
									description="Browse single-origin pour overs and order ahead with instant QRIS."
								/>
								<MediaBlock
									kind="image"
									compact
									images={[
										{ url: '/redesign/thumb-kopi-pos.jpg', alt: 'Meja bar Kopi Senja', state: 'made' },
										{ url: '/redesign/thumb-bima-portfolio.jpg', alt: 'Halaman depan portofolio Bima', state: 'made' },
										{ url: '', alt: 'Es kopi susu gula aren', state: 'waiting' },
										{ url: '', alt: 'Croissant hangat', state: 'failed' },
									]}
								/>
								<MediaBlock
									kind="voice"
									voiceLabel="Nomi voice summary"
									transcript="Today’s sales reached Rp 3.2 million with 84 cups sold. Matcha Oat Latte was your top seller."
								/>
								<MediaBlock
									kind="sources"
									sources={[
										{ kind: 'web', title: 'Bank Indonesia QRIS Guide', detail: 'bi.go.id', href: 'https://www.bi.go.id' },
										{ kind: 'file', title: 'BCA-Statement-Oct.pdf', pages: [2, 3], fileId: 'f-1' },
									]}
									onOpenFile={(src) => pushToast('Opening source', `${src.title} (p. ${src.pages?.join(', ')})`, 'info')}
								/>
								<MediaBlock
									kind="memory"
									memoryMode="saved"
									facts={['Shop closes at 22:00 WIB on weekends', 'Preferred receipt format: digital WhatsApp link']}
									undone={demoMemoryUndone}
									onUndoMemory={() => {
										demoMemoryUndone = true;
										pushToast('Note forgotten', undefined, 'info');
									}}
								/>
								<RunStateCard kind="summary" replacedCount={18} />
								<RunStateCard
									kind="stopped"
									title="Paused by you"
									primaryLabel="Resume"
									tasks={[
										{ agent: 'dana', title: 'Checked October receipts', state: 'done' },
										{ agent: 'koda', title: 'Updating checkout receipt layout', detail: 'Paused before saving', state: 'stopped' },
										{ agent: 'sora', title: 'Design promo banner', state: 'waiting' },
									]}
									onPrimary={() => pushToast('Resuming tasks', undefined, 'info')}
								/>
								<RunStateCard
									kind="quota"
									title="You’ve used this month’s credits"
									body="Upgrade your plan or add your own key to continue."
									primaryLabel="Upgrade plan"
									secondaryLabel="Use my own key"
									onPrimary={() => pushToast('Opening plans', undefined, 'info')}
									onSecondary={() => pushToast('Opening settings', undefined, 'info')}
								/>
								<RunStateCard
									kind="failed"
									title="Couldn’t finish this reply"
									body="Your message is safe. Try again or switch models."
									primaryLabel="Try again"
									secondaryLabel="Switch model"
									onPrimary={() => pushToast('Trying again', undefined, 'info')}
									onSecondary={() => pushToast('Opening model picker', undefined, 'info')}
								/>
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

						<SpecimenCard
							title="PresenceStrip · Collaborators, popover & follow banner"
							responsive
							align="stretch"
							code={`<PresenceStrip members={members} followingId={followingId} onFollow={(id) => (followingId = id)} onStopFollow={() => (followingId = null)} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<div class="presence-demo-row">
									<span class="presence-demo-label">Live project header</span>
									<PresenceStrip
										display="avatars"
										members={demoPresenceMembers}
										maxVisible={3}
										followingId={demoPresenceFollowing}
										onFollow={(id) => {
											demoPresenceFollowing = id;
											pushToast('Following collaborator', undefined, 'info');
										}}
										onStopFollow={() => (demoPresenceFollowing = null)}
									/>
								</div>
								<PresenceStrip
									display="banner"
									members={demoPresenceBannerMembers}
									followingId={demoPresenceFollowing}
									onStopFollow={() => (demoPresenceFollowing = null)}
								/>
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="PeerCursor · Multi-tone composite stage overlay"
							responsive
							align="stretch"
							code={`<PeerCursor name="Sari Wulandari" x={26} y={34} tone="teal" />\n<PeerCursor name="Raka Pratama" x={78} y={52} tone="orange" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<div class="row-wrap">
									<Button
										variant="secondary"
										size="sm"
										onclick={() => (demoCursorsActive = !demoCursorsActive)}
									>
										<span>{demoCursorsActive ? 'Hide cursors' : 'Show cursors'}</span>
									</Button>
								</div>
								<div class="pcur-demo-canvas">
									<div class="pcur-demo-card">
										<span class="pcur-demo-title">Warung Kopi Menu · Preview</span>
										<span class="pcur-demo-sub">3 collaborators pointing live on the stage</span>
									</div>
									<PeerCursor name="Sari Wulandari" x={10} y={16} tone="teal" active={demoCursorsActive} />
									<PeerCursor name="Raka Pratama" x={88} y={20} tone="orange" active={demoCursorsActive} />
									<PeerCursor name="Nadia Putri" x={16} y={70} tone="violet" active={demoCursorsActive} />
								</div>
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
							title="AuthShell · editorial with AuthCard"
							responsive
							align="stretch"
							code={`<AuthShell layout="editorial" homeHref="/" homeLabel="Nomi" {crew} footer={legal}>\n  <AuthCard method="code" copy={copy} google={google} attach={submit} />\n</AuthShell>`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<AuthShell layout="editorial" homeHref="#" homeLabel="Nomi" crew={demoAuthCrew}>
								{#snippet footer()}
									<span>Ketentuan · Kebijakan Privasi</span>
								{/snippet}
								<AuthCard
									method="code"
									copy={demoAuthCopy}
									bind:email={demoAuthEmail}
									google={demoGoogle}
									lastUsed={{ method: 'google', label: 'Terakhir kamu masuk dengan Google' }}
								/>
							</AuthShell>
						</SpecimenCard>

						<SpecimenCard
							title="AuthCard · error, password and pending states"
							responsive
							align="stretch"
							code={`<AuthCard method="password" copy={copy} errors={{ password: m.signin_wrong() }} />\n<AuthCard method="code" copy={copy} pending alert={{ title: m.signin_too_many_codes() }} />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<AuthCard
									method="password"
									copy={{ ...demoAuthCopy, title: 'Masuk ke Nomi', subtitle: 'Selamat datang kembali.', submit: 'Masuk', submitting: 'Sedang masuk…' }}
									email="budi@warungkopi.id"
									errors={{ password: 'Kata sandinya belum cocok. Coba lagi, atau masuk dengan kode lewat email.' }}
									links={[{ label: 'Masuk dengan kode lewat email', href: '#' }, { label: 'Lupa kata sandi?', href: '#forgot' }]}
								/>
								<AuthCard
									method="code"
									copy={demoAuthCopy}
									email="budi@warungkopi.id"
									pending
									alert={{ title: 'Kamu sudah meminta terlalu banyak kode. Coba lagi sekitar 1 jam lagi.' }}
								/>
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="AuthStep & OtpInput"
							responsive
							align="stretch"
							code={`<AuthStep title={m.verify_title()} subtitle={m.verify_sub({ email, minutes })}>\n  <OtpInput name="code" label={m.code_label()} digitLabel={(n) => m.code_digit({ n: String(n) })} bind:value={code} />\n</AuthStep>`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<AuthStep
									title="Cek email kamu"
									subtitle="Masukkan 6 digit kode yang kami kirim ke b•••@warungkopi.id. Kodenya berlaku 10 menit."
								>
									<OtpInput label="Kode 6 digit" digitLabel={(n) => `Digit ${n} dari 6`} bind:value={demoOtp} oncomplete={(c) => pushToast('Kode lengkap', c)} />
								</AuthStep>
								<AuthStep title="Cek email kamu" alert={{ title: 'Kode ini sudah tidak berlaku. Mulai lagi untuk dapat kode baru.', actionLabel: 'Mulai lagi', onAction: () => pushToast('Mulai lagi') }} />
								<OtpInput label="Kode 6 digit" digitLabel={(n) => `Digit ${n} dari 6`} value="123456" error="Kodenya belum cocok. Sisa 4 kali coba." />
							</div>
						</SpecimenCard>

						<SpecimenCard
							title="AuthShell steps, ChoiceChips & WorkspacePreview"
							responsive
							align="stretch"
							code={`<AuthShell layout="steps" homeHref="/" homeLabel="Nomi" progress={{ step: 2, total: 4, label: 'Langkah 2 dari 4' }} back={{ href: '?step=name', label: 'Kembali' }} previewLabel="Pratinjau workspace kamu">\n  <AuthStep size="lg" title="Apa peran kamu?">\n    <ChoiceChips name="role" label="Peran kamu" labelVisibility="hidden" options={roles} bind:value={role} />\n  </AuthStep>\n  {#snippet preview()}<WorkspacePreview ... />{/snippet}\n  {#snippet actions()}<Button variant="ghost">Lewati</Button><Button variant="primary">Lanjut</Button>{/snippet}\n</AuthShell>`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<AuthShell
									layout="steps"
									homeHref="#"
									homeLabel="Nomi"
									progress={{ step: 2, total: 4, label: 'Langkah 2 dari 4' }}
									back={{ href: '#', label: 'Kembali' }}
									previewLabel="Pratinjau workspace kamu"
								>
									<AuthStep size="lg" title="Apa peran kamu?" subtitle="Kru Nomi menyesuaikan saran dan cara menjelaskan dengan peran kamu.">
										<ChoiceChips
											name="ds-role"
											label="Peran kamu"
											labelVisibility="hidden"
											options={[
												{ value: 'business_owner', label: 'Pemilik usaha' },
												{ value: 'founder', label: 'Founder' },
												{ value: 'engineer', label: 'Engineer' },
												{ value: 'designer', label: 'Desainer' },
												{ value: 'marketer', label: 'Marketer' },
											]}
											bind:value={demoRole}
										/>
									</AuthStep>
									{#snippet preview()}
										<WorkspacePreview
											workspace="Kopi Budi"
											name="Budi Santoso"
											role={demoRole ? 'Pemilik usaha' : ''}
											greeting="Mau buat apa, Budi?"
											composer="Ceritakan aplikasi yang kamu mau…"
											starters={[
												{ label: 'Kasir dan pre-order QRIS', prompt: 'Kasir dan pre-order QRIS', agent: 'koda' },
												{ label: 'Stok bahan harian', prompt: 'Stok bahan harian', agent: 'dana' },
											]}
											nav={['Beranda', 'Obrolan', 'Proyek']}
											highlight="profile"
										/>
									{/snippet}
									{#snippet actions()}
										<Button variant="ghost">Lewati</Button>
										<Button variant="primary" onclick={() => pushToast('Lanjut')}>Lanjut</Button>
									{/snippet}
								</AuthShell>
								<ChoiceChips
									name="ds-size"
									label="Berapa orang di tim kamu?"
									options={[
										{ value: '1_5', label: '1–5 orang' },
										{ value: '6_10', label: '6–10 orang' },
										{ value: '11_50', label: '11–50 orang' },
									]}
									value=""
									error="Pilih salah satu dulu."
								/>
								<WorkspacePreview
									workspace=""
									name=""
									role=""
									greeting="Mau buat apa hari ini?"
									composer="Ceritakan aplikasi yang kamu mau…"
									starters={[{ label: 'Website usaha', prompt: 'Website usaha', agent: 'koda' }]}
									nav={['Beranda', 'Obrolan', 'Proyek']}
								/>
							</div>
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
							title="InboxRow, WorkEntry & 5 Honest System States"
							responsive
							align="stretch"
							code={`<InboxRow title="Finflow is live" time="08:40" agent="koda" unread onOpen={open} onMarkRead={markRead} />\n<StateBanner kind="cost" actionLabel="Run build" />`}
							onCopy={() => pushToast('Copied code', undefined, 'info')}
						>
							<div class="block-stack">
								<Card padding="none">
									<InboxRow title="Budi mengundangmu ke Warung Kopi" detail="Kamu bergabung sebagai anggota" time="09:12" initials="BS">
										{#snippet actions()}
											<Button size="sm" onclick={() => pushToast('Undangan ditolak', undefined, 'info')}>Tolak</Button>
											<Button variant="primary" size="sm" onclick={() => pushToast('Kamu bergabung ke Warung Kopi')}>Gabung</Button>
										{/snippet}
									</InboxRow>
									<InboxRow
										title="Finflow sudah tayang"
										detail="Versi baru bisa dibuka semua orang"
										time="08:40"
										agent="koda"
										unread={!demoInboxDone}
										onMarkRead={() => (demoInboxDone = true)}
										onOpen={() => pushToast('Opening Finflow', undefined, 'info')}
									/>
								</Card>
								<WorkEntry roomy agent="dana" name="Tagihan belum dibayar" time="08:00" label="Tagihan belum dibayar, 08:00" state="done" onOpen={() => pushToast('Tagihan belum dibayar', undefined, 'info')} />
								<WorkEntry roomy agent="tara" name="Ingatkan pelanggan yang telat bayar" time="09:00" label="Ingatkan pelanggan yang telat bayar, 09:00" state="waiting" status="Menunggu persetujuanmu" onOpen={() => pushToast('Ingatkan pelanggan yang telat bayar', undefined, 'info')} />
								<WorkEntry roomy agent="sora" name="Ide foto menu" time="10:00" label="Ide foto menu, 10:00" state="planned" onOpen={() => pushToast('Ide foto menu', undefined, 'info')} />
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

	.demo-canvas-panel {
		display: flex;
		width: min(100%, 320px);
		height: 480px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		overflow: hidden;
	}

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

	.prose-demo-box {
		width: 100%;
		padding: 16px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.presence-demo-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		width: 100%;
		padding: 10px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.presence-demo-label {
		font-size: 12.5px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.pcur-demo-canvas {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 100%;
		height: 220px;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background-color: var(--nv-surface);
		background-image: radial-gradient(var(--nv-border-strong) 1px, transparent 1px);
		background-size: 16px 16px;
	}

	.pcur-demo-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 4px;
		padding: 14px 18px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		text-align: center;
	}

	.pcur-demo-title {
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.pcur-demo-sub {
		font-size: 12px;
		color: var(--nv-text-3);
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
			background: var(--nv-scrim);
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
