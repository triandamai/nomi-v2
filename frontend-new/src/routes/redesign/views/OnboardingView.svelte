<script lang="ts">
	import { Check, ChevronDown } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import WorkspacePreview from '$lib/ui/blocks/WorkspacePreview.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import ChoiceChips from '$lib/ui/primitives/ChoiceChips.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import AuthShell from '$lib/ui/shells/AuthShell.svelte';
	import AuthStep from '$lib/ui/blocks/AuthStep.svelte';
	import type { StarterChipItem } from '$lib/ui/blocks/StarterChips.svelte';
	import type { NomiRedesignStore } from '../store.svelte';

	type Props = { store: NomiRedesignStore };
	let { store }: Props = $props();

	type Step = 'consent' | 'name' | 'role' | 'business' | 'heard' | 'finish';
	type TierId = 'starter' | 'pro' | 'max';
	const STEPS: { id: Step; label: string }[] = [
		{ id: 'consent', label: 'Persetujuan' },
		{ id: 'name', label: 'Nama' },
		{ id: 'role', label: 'Peran' },
		{ id: 'business', label: 'Usaha' },
		{ id: 'heard', label: 'Sumber' },
		{ id: 'finish', label: 'Selesai' },
	];
	const ORDER: Step[] = ['consent', 'name', 'role', 'business', 'heard'];
	const TIER_ORDER: TierId[] = ['starter', 'pro', 'max'];

	const FREE_PLAN = {
		name: 'Free',
		badge: 'Sekarang',
		price: 'Rp 0',
		items: ['DeepSeek Flash & Haiku 5.5', '2 proyek', '1 published app (subdomain)', '100 MB storage', 'WebContainer / 5 jam sandbox (small)'],
	} as const;

	const UPGRADE_PLANS: Record<TierId, { name: string; badge: string; monthly: string; annual: string; was: string; yearlyNote: string; items: string[] }> = {
		starter: {
			name: 'Starter',
			badge: 'Hemat',
			monthly: 'Rp 99.000/bln',
			annual: 'Rp 79.000/bln',
			was: 'Rp 99.000',
			yearlyNote: 'Ditagih Rp 948.000/tahun',
			items: ['DeepSeek V4 Pro & Gemini 4 Hydrogen', '5 proyek', '2 published app aktif', '500 MB storage', '15 jam sandbox (small) / bulan'],
		},
		pro: {
			name: 'Pro',
			badge: 'Populer',
			monthly: 'Rp 249.000/bln',
			annual: 'Rp 199.000/bln',
			was: 'Rp 249.000',
			yearlyNote: 'Ditagih Rp 2.388.000/tahun',
			items: ['Claude Sonnet 5.5 & Gemini 4 Neon', '15 proyek', '5 published app aktif', '2 GB storage', '30 jam sandbox (default) / bulan', 'Custom domain'],
		},
		max: {
			name: 'Max',
			badge: 'Kapasitas penuh',
			monthly: 'Rp 599.000/bln',
			annual: 'Rp 479.000/bln',
			was: 'Rp 599.000',
			yearlyNote: 'Ditagih Rp 5.748.000/tahun',
			items: ['Claude Opus 5.5 & Gemini 4 Carbon', '50 proyek', '15 published app aktif', '10 GB storage', '60 jam sandbox (default) / bulan', 'Custom domain'],
		},
	};

	let step = $state<Step>('name');
	let name = $state('');
	let role = $state('');
	let workspace = $state('');
	let type = $state('');
	let size = $state('');
	let heard = $state('');
	let upgradeTier = $state<TierId>('pro');
	let billingCycle = $state<'monthly' | 'annual'>('annual');
	let freeOpen = $state(false);

	const activeUpgrade = $derived(UPGRADE_PLANS[upgradeTier]);

	const index = $derived(ORDER.indexOf(step));
	const progress = $derived(step === 'finish' ? undefined : { step: index + 1, total: ORDER.length, label: `Langkah ${index + 1} dari ${ORDER.length}` });
	const firstName = $derived(name.trim().split(/\s+/)[0] ?? '');
	const next = () => (step = index < ORDER.length - 1 ? ORDER[index + 1] : 'finish');

	const roles = [
		{ value: 'business_owner', label: 'Pemilik usaha' },
		{ value: 'founder', label: 'Founder' },
		{ value: 'ceo', label: 'CEO' },
		{ value: 'builder', label: 'Builder' },
		{ value: 'engineer', label: 'Engineer' },
		{ value: 'designer', label: 'Desainer' },
		{ value: 'marketer', label: 'Marketer' },
		{ value: 'freelancer', label: 'Freelancer' },
		{ value: 'student', label: 'Pelajar atau mahasiswa' },
		{ value: 'other', label: 'Lainnya' },
	];
	const types = [
		{ value: 'food_beverage', label: 'Makanan dan minuman' },
		{ value: 'retail', label: 'Toko atau retail' },
		{ value: 'services', label: 'Jasa' },
		{ value: 'creative', label: 'Kreatif atau agensi' },
		{ value: 'technology', label: 'Teknologi' },
		{ value: 'education', label: 'Pendidikan' },
		{ value: 'health_beauty', label: 'Kesehatan dan kecantikan' },
		{ value: 'other', label: 'Lainnya' },
	];
	const sizes = [
		{ value: '1_5', label: '1–5 orang' },
		{ value: '6_10', label: '6–10 orang' },
		{ value: '11_50', label: '11–50 orang' },
		{ value: '51_200', label: '51–200 orang' },
		{ value: '201_plus', label: 'Lebih dari 200 orang' },
	];
	const sources = [
		{ value: 'instagram', label: 'Instagram' },
		{ value: 'tiktok', label: 'TikTok' },
		{ value: 'youtube', label: 'YouTube' },
		{ value: 'google', label: 'Google' },
		{ value: 'ai_assistant', label: 'Asisten AI, misalnya ChatGPT' },
		{ value: 'friend', label: 'Teman atau rekan kerja' },
		{ value: 'community', label: 'Grup WhatsApp atau komunitas' },
		{ value: 'x', label: 'X (Twitter)' },
		{ value: 'facebook', label: 'Facebook' },
		{ value: 'other', label: 'Lainnya' },
	];
	const starterLabels: Record<string, string[]> = {
		food_beverage: ['Kasir dan pre-order QRIS', 'Stok bahan harian'],
		retail: ['Toko online dengan QRIS', 'Catatan stok barang'],
		services: ['Booking jadwal servis', 'Tagihan pelanggan'],
		creative: ['Portofolio untuk klien', 'Brief dan revisi proyek'],
		technology: ['Dashboard internal tim', 'Portal pelanggan'],
		education: ['Pendaftaran kelas', 'Absensi murid'],
		health_beauty: ['Booking perawatan', 'Data pelanggan'],
		other: ['Website usaha', 'Rekap penjualan harian'],
	};

	const labelOf = (options: { value: string; label: string }[], value: string) => options.find((option) => option.value === value)?.label;
	const starters = $derived<StarterChipItem[]>(
		(starterLabels[type] ?? starterLabels.other).map((label, i) => ({ label, prompt: label, agent: i === 0 ? 'koda' : 'dana' })),
	);
	const highlight = $derived(step === 'business' ? 'workspace' : step === 'role' || step === 'name' ? 'profile' : step === 'heard' ? 'starters' : null);

	const copy = $derived(
		{
			consent: ['Sebelum mulai', 'Baca Ketentuan Layanan dan Kebijakan Privasi kami. Isinya soal akun kamu, pemakaian AI, dan data yang kami proses.'],
			name: ['Mau dipanggil siapa?', 'Kru Nomi akan memanggil kamu dengan nama ini.'],
			role: ['Apa peran kamu?', 'Kru Nomi menyesuaikan saran dan cara menjelaskan dengan peran kamu.'],
			business: ['Ceritakan usaha atau tim kamu', 'Kru Nomi memakai ini supaya contoh dan hasilnya sesuai usaha kamu.'],
			heard: ['Kamu tahu Nomi dari mana?', 'Pilih satu. Ini membantu kami menjangkau orang seperti kamu.'],
			finish: [`Siap, ${firstName || 'Budi'}!`, 'Mulai gratis sekarang, atau upgrade untuk model dan sandbox lebih besar.'],
		}[step],
	);
</script>

<svelte:window
	onhashchange={() => {
		const asked = location.hash.slice(1) as Step;
		if (ORDER.includes(asked)) step = asked;
	}}
/>

<div class="ob-page">
	<nav class="ob-steps" aria-label="Langkah onboarding">
		{#each STEPS as item (item.id)}
			<Button size="sm" variant={step === item.id ? 'secondary' : 'ghost'} onclick={() => (step = item.id)}>{item.label}</Button>
		{/each}
	</nav>

	<AuthShell
		layout="steps"
		homeHref="#"
		homeLabel="Nomi"
		{progress}
		back={index > 1 ? { href: `#${ORDER[index - 1]}`, label: 'Kembali' } : undefined}
		previewLabel="Pratinjau workspace kamu"
	>
		{#snippet preview()}
			<WorkspacePreview
				{workspace}
				{name}
				role={labelOf(roles, role) ?? ''}
				greeting={firstName ? `Mau buat apa, ${firstName}?` : 'Mau buat apa hari ini?'}
				composer="Ceritakan aplikasi yang kamu mau…"
				{starters}
				nav={['Beranda', 'Obrolan', 'Proyek']}
				{highlight}
			/>
		{/snippet}

		{#snippet actions()}
			{#if step === 'consent'}
				<Button variant="ghost" size="lg" onclick={() => store.openAuth()}>Keluar</Button>
				<Button variant="primary" size="lg" onclick={next}>Setuju dan lanjut</Button>
			{:else if step === 'finish'}
				<Button variant="ghost" size="lg" onclick={() => store.openHome()}>Mulai dengan Free</Button>
				<Button variant="primary" size="lg" onclick={() => { store.toast(`Upgrade ke ${activeUpgrade.name}`, 'Membuka halaman pembayaran…'); store.openHome(); }}>
					Upgrade ke {activeUpgrade.name}
				</Button>
			{:else}
				{#if step !== 'name'}<Button variant="ghost" size="lg" onclick={next}>Lewati</Button>{/if}
				<Button variant="primary" size="lg" onclick={next}>Lanjut</Button>
			{/if}
		{/snippet}

		<AuthStep size="lg" title={copy[0]} subtitle={copy[1]}>
			{#if step === 'consent'}
				<ul class="ob-docs">
					<li><span class="ob-doc-title">Ketentuan Layanan</span><span class="ob-doc-meta">Versi 2.0</span></li>
					<li><span class="ob-doc-title">Kebijakan Privasi</span><span class="ob-doc-meta">Versi 2.0</span></li>
				</ul>
				<div class="ob-form ob-checks">
					<Checkbox label="Saya berusia 18 tahun ke atas dan setuju dengan Ketentuan Layanan dan Kebijakan Privasi." />
					<Checkbox label="Kirimi saya kabar produk dan promo lewat email." />
				</div>
			{:else if step === 'name'}
				<Input label="Nama" placeholder="cth. Budi Santoso" value={name} required oninput={(value) => (name = value)} />
			{:else if step === 'role'}
				<ChoiceChips name="role" label="Peran kamu" labelVisibility="hidden" options={roles} bind:value={role} />
			{:else if step === 'business'}
				<div class="ob-form">
					<Input label="Nama workspace" placeholder="cth. Kopi Budi" helper="Biasanya nama usaha atau tim kamu." value={workspace} oninput={(value) => (workspace = value)} />
					<ChoiceChips name="type" label="Bidang usaha" options={types} bind:value={type} />
					<ChoiceChips name="size" label="Berapa orang di tim kamu?" options={sizes} bind:value={size} />
				</div>
			{:else if step === 'heard'}
				<ChoiceChips name="heard" label="Tempat kamu tahu Nomi" labelVisibility="hidden" options={sources} bind:value={heard} />
			{:else}
				<div class="ob-paywall">
					<div class="ob-free">
						<button type="button" class="ob-free-row" aria-expanded={freeOpen} onclick={() => (freeOpen = !freeOpen)}>
							<span class="ob-row-left">
								<span class="ob-plan-name">{FREE_PLAN.name}</span>
								<Badge tone="neutral">{FREE_PLAN.badge}</Badge>
							</span>
							<span class="ob-row-right">
								<span class="ob-free-price">{FREE_PLAN.price}</span>
								<span class="ob-chevron" class:ob-chevron-open={freeOpen}><Icon icon={ChevronDown} size={15} /></span>
							</span>
						</button>
						{#if freeOpen}
							<ul class="ob-list ob-free-list">
								{#each FREE_PLAN.items as item (item)}
									<li><Icon icon={Check} size={14} /><span>{item}</span></li>
								{/each}
							</ul>
						{/if}
					</div>

					<div class="ob-billing-row">
						<span class="ob-billing-label">Pilih paket upgrade</span>
						<div class="ob-cycle" role="radiogroup" aria-label="Siklus tagihan">
							<button type="button" role="radio" aria-checked={billingCycle === 'monthly'} class:ob-cycle-on={billingCycle === 'monthly'} onclick={() => (billingCycle = 'monthly')}>Bulanan</button>
							<button type="button" role="radio" aria-checked={billingCycle === 'annual'} class:ob-cycle-on={billingCycle === 'annual'} onclick={() => (billingCycle = 'annual')}>Tahunan −20%</button>
						</div>
					</div>

					<div class="ob-cards" role="radiogroup" aria-label="Paket berbayar">
						{#each TIER_ORDER as id (id)}
							{@const plan = UPGRADE_PLANS[id]}
							{@const selected = upgradeTier === id}
							<div class="ob-card" class:ob-card-active={selected}>
								<button type="button" role="radio" aria-checked={selected} class="ob-card-head" onclick={() => (upgradeTier = id)}>
									<span class="ob-row-left">
										<span class="ob-radio" class:ob-radio-on={selected} aria-hidden="true"></span>
										<span class="ob-plan-name">{plan.name}</span>
										<Badge tone={selected ? 'accent' : 'neutral'}>{plan.badge}</Badge>
									</span>
									<span class="ob-price-block">
										<span class="ob-price">
											<span>{billingCycle === 'annual' ? plan.annual : plan.monthly}</span>
											{#if billingCycle === 'annual'}<s class="ob-was">{plan.was}</s>{/if}
										</span>
										{#if selected && billingCycle === 'annual'}
											<span class="ob-note">{plan.yearlyNote}</span>
										{/if}
									</span>
								</button>
								{#if selected}
									<ul class="ob-list ob-card-list">
										{#each plan.items as item (item)}
											<li><Icon icon={Check} size={14} /><span>{item}</span></li>
										{/each}
									</ul>
								{/if}
							</div>
						{/each}
					</div>
				</div>
			{/if}
		</AuthStep>
	</AuthShell>
</div>

<style>
	.ob-page {
		position: relative;
		flex: 1;
	}

	.ob-steps {
		position: sticky;
		inset-block-start: 0;
		z-index: 5;
		display: flex;
		width: 100%;
		flex-wrap: nowrap;
		overflow-x: auto;
		gap: 4px;
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.ob-form {
		display: grid;
		gap: 28px;
	}

	.ob-checks {
		gap: 12px;
	}

	.ob-docs {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		list-style: none;
	}

	.ob-docs li {
		display: flex;
		min-height: 48px;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 14px;
	}

	.ob-docs li + li {
		border-top: 1px solid var(--nv-border);
	}

	.ob-doc-title {
		font-size: 14px;
		font-weight: 600;
	}

	.ob-doc-meta {
		color: var(--nv-text-3);
		font-size: 12px;
	}

	.ob-paywall {
		display: grid;
		gap: 12px;
	}

	.ob-free {
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
	}

	.ob-free-row {
		display: flex;
		width: 100%;
		min-height: 46px;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 16px;
		border: 0;
		border-radius: var(--nv-r-lg);
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		cursor: pointer;
	}

	.ob-free-row:focus-visible,
	.ob-card-head:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	.ob-row-left,
	.ob-row-right {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.ob-plan-name {
		font-size: 15px;
		font-weight: 600;
	}

	.ob-free-price {
		color: var(--nv-text-2);
		font-size: 14px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.ob-chevron {
		display: inline-flex;
		color: var(--nv-text-3);
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ob-chevron-open {
		transform: rotate(180deg);
	}

	.ob-billing-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.ob-billing-label {
		color: var(--nv-text-3);
		font-size: 12.5px;
		font-weight: 500;
	}

	.ob-cycle {
		display: inline-flex;
		padding: 2px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface-2);
	}

	.ob-cycle button {
		min-height: 28px;
		padding: 0 10px;
		border: 0;
		border-radius: calc(var(--nv-r-md) - 2px);
		background: transparent;
		color: var(--nv-text-3);
		font: inherit;
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.ob-cycle button.ob-cycle-on {
		background: var(--nv-surface);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-xs);
	}

	.ob-cards {
		display: grid;
		gap: 8px;
	}

	.ob-card {
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		transition:
			border-color var(--nv-dur-fast) ease,
			background-color var(--nv-dur-fast) ease;
	}

	.ob-card-active {
		border-color: color-mix(in oklab, var(--nv-accent) 48%, var(--nv-border-strong));
		background: linear-gradient(180deg, color-mix(in oklab, var(--nv-accent-soft) 55%, var(--nv-surface)) 0%, var(--nv-surface) 100%);
		box-shadow: var(--nv-shadow-card);
	}

	.ob-card-head {
		display: flex;
		width: 100%;
		min-height: 54px;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px 12px;
		padding: 12px 16px;
		border: 0;
		border-radius: var(--nv-r-lg);
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		text-align: start;
		cursor: pointer;
	}

	.ob-radio {
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		border: 1.5px solid var(--nv-input-border);
		border-radius: var(--nv-r-pill);
	}

	.ob-radio-on {
		border-color: var(--nv-accent);
		box-shadow: inset 0 0 0 4px var(--nv-accent);
	}

	.ob-price-block {
		display: grid;
		justify-items: end;
		gap: 2px;
	}

	.ob-price {
		display: inline-flex;
		align-items: baseline;
		gap: 6px;
		font-size: 16px;
		font-weight: 600;
		letter-spacing: -0.02em;
		font-variant-numeric: tabular-nums;
	}

	.ob-was {
		color: var(--nv-text-3);
		font-size: 12.5px;
		font-weight: 400;
	}

	.ob-note {
		color: var(--nv-text-3);
		font-size: 11.5px;
		font-variant-numeric: tabular-nums;
	}

	.ob-list {
		display: grid;
		gap: 7px;
		margin: 0;
		padding: 0;
		color: var(--nv-text-2);
		font-size: 13.5px;
		line-height: 1.4;
		list-style: none;
	}

	.ob-list li {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.ob-list :global(svg) {
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.ob-free-list {
		padding: 12px 16px 14px;
		border-top: 1px solid var(--nv-border);
	}

	.ob-card-list {
		padding: 12px 16px 16px;
		border-top: 1px solid var(--nv-border);
	}

	.ob-card-list :global(svg) {
		color: var(--nv-accent-text);
	}
</style>
