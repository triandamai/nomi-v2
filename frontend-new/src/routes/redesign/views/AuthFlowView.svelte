<script lang="ts">
	import AuthCard from '$lib/ui/blocks/AuthCard.svelte';
	import AuthStep from '$lib/ui/blocks/AuthStep.svelte';
	import OtpInput from '$lib/ui/blocks/OtpInput.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import AuthShell, { type AuthShellMember } from '$lib/ui/shells/AuthShell.svelte';
	import type { NomiRedesignStore } from '../store.svelte';

	type Props = { store: NomiRedesignStore };
	let { store }: Props = $props();

	type Step = 'empty' | 'loading' | 'error' | 'password' | 'code' | 'expired';
	const STEPS: { id: Step; label: string }[] = [
		{ id: 'empty', label: 'Masuk' },
		{ id: 'loading', label: 'Mengirim' },
		{ id: 'error', label: 'Galat' },
		{ id: 'password', label: 'Kata sandi' },
		{ id: 'code', label: 'Kode' },
		{ id: 'expired', label: 'Kedaluwarsa' },
	];

	let step = $state<Step>('empty');
	let email = $state('budi@warungkopi.id');
	let otp = $state('');

	const copy = {
		title: 'Masuk atau buat akun',
		subtitle: 'Kami kirim kode 6 digit ke email kamu. Kalau belum punya akun, kami buatkan sekalian.',
		email: 'Email',
		emailPlaceholder: 'cth. budi@warungkopi.id',
		password: 'Kata sandi',
		submit: 'Lanjutkan dengan email',
		submitting: 'Mengirim kode…',
		or: 'atau',
	};
	const google = { label: 'Lanjutkan dengan Google', action: '#', fields: {} };
	const crew: AuthShellMember[] = [
		{ agent: 'koda', name: 'Koda', role: 'Builder' },
		{ agent: 'dana', name: 'Dana', role: 'Keuangan' },
		{ agent: 'kala', name: 'Kala', role: 'Jadwal' },
		{ agent: 'sora', name: 'Sora', role: 'Desain' },
		{ agent: 'rena', name: 'Rena', role: 'Riset' },
	];
</script>

<div class="af-page" data-nv-scroll>
	<div class="af-steps" role="group" aria-label="Keadaan layar">
		{#each STEPS as item (item.id)}
			<Button size="sm" variant={step === item.id ? 'primary' : 'ghost'} onclick={() => (step = item.id)}>{item.label}</Button>
		{/each}
	</div>

	<AuthShell layout={step === 'code' || step === 'expired' ? 'centered' : 'editorial'} homeHref="#" homeLabel="Nomi" {crew}>
		{#snippet footer()}
			<span>Ketentuan · Kebijakan Privasi</span>
		{/snippet}

		{#if step === 'code'}
			<AuthStep
				title="Cek email kamu"
				subtitle="Masukkan 6 digit kode yang kami kirim ke b•••@warungkopi.id. Kodenya berlaku 10 menit."
			>
				<OtpInput
					label="Kode 6 digit"
					digitLabel={(n) => `Digit ${n} dari 6`}
					bind:value={otp}
					oncomplete={() => {
						store.toast('Kode cocok', 'Selamat datang, Budi');
						store.openOnboarding();
					}}
				/>
				<div class="af-help">
					<p class="af-quiet">Belum masuk? Cek folder spam.</p>
					<div class="af-actions">
						<Button variant="secondary" size="lg" width="full" disabled>
							<span class="af-timer" role="timer">Kirim ulang dalam 45 detik</span>
						</Button>
						<Button variant="ghost" size="lg" width="full" onclick={() => (step = 'empty')}>Ganti email</Button>
					</div>
				</div>
			</AuthStep>
		{:else if step === 'expired'}
			<AuthStep
				title="Cek email kamu"
				alert={{ title: 'Kode ini sudah tidak berlaku. Mulai lagi untuk dapat kode baru.', actionLabel: 'Mulai lagi', onAction: () => (step = 'empty') }}
			/>
		{:else}
			<AuthCard
				method={step === 'password' ? 'password' : 'code'}
				copy={step === 'password' ? { ...copy, title: 'Masuk ke Nomi', subtitle: 'Selamat datang kembali.', submit: 'Masuk', submitting: 'Sedang masuk…' } : copy}
				bind:email
				{google}
				pending={step === 'loading'}
				errors={step === 'password' ? { password: 'Kata sandinya belum cocok. Coba lagi, atau masuk dengan kode lewat email.' } : {}}
				alert={step === 'error' ? { title: 'Kamu sudah meminta terlalu banyak kode. Coba lagi sekitar 1 jam lagi.' } : undefined}
				lastUsed={{ method: 'google', label: 'Terakhir kamu masuk dengan Google' }}
				links={step === 'password' ? [{ label: 'Masuk dengan kode lewat email', href: '#' }, { label: 'Lupa kata sandi?', href: '#forgot' }] : []}
			/>
		{/if}
	</AuthShell>
</div>

<style>
	.af-page {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
	}

	.af-steps {
		display: flex;
		flex-wrap: nowrap;
		align-items: center;
		overflow-x: auto;
		gap: 4px;
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.af-help {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.af-actions {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.af-timer {
		font-variant-numeric: tabular-nums;
	}

	.af-quiet {
		margin: 0;
		color: var(--nv-text-3);
		font-size: 13px;
		font-variant-numeric: tabular-nums;
	}
</style>
