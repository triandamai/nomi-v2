<script lang="ts">
	import { Download, KeyRound, Moon, Sun } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import PlanCard from '$lib/ui/blocks/PlanCard.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsShell, { type SettingsSectionId } from '$lib/ui/blocks/SettingsShell.svelte';
	import { MODELS, type NomiRedesignStore } from '../store.svelte';

	type Props = { store: NomiRedesignStore };
	let { store }: Props = $props();

	let section = $state<SettingsSectionId>('general');
	let language = $state('id');
	let displayName = $state('Budi Santoso');
	let username = $state('budi-kopi');
	let autoMemory = $state(true);
	let pushNeedsYou = $state(true);
	let emailDigest = $state(false);
	let byokOpenAi = $state('sk-proj-••••••••8a2f');
</script>

<div class="settings-page" data-nv-scroll>
	<header class="s-head">
		<div>
			<h1>Settings</h1>
			<p>Workspace, crew specialists, models, connections, memory, and billing.</p>
		</div>
		<div class="s-head-actions">
			<Button variant="secondary" size="sm" onclick={() => store.openOnboarding()}>
				<span>Onboarding</span>
			</Button>
			<Button variant="ghost" size="sm" onclick={() => store.openAuth()}>
				<span>Sign in flow</span>
			</Button>
		</div>
	</header>

	<SettingsShell bind:active={section}>
		{#if section === 'general'}
			<div class="s-card">
				<SettingRow title="Appearance" hint="Obsidian dark or warm architectural light.">
					{#snippet control()}
						<div class="theme-switch">
							<button type="button" data-active={store.theme === 'dark'} onclick={() => (store.theme = 'dark')}>
								<Icon icon={Moon} size={13} />
								<span>Dark</span>
							</button>
							<button type="button" data-active={store.theme === 'light'} onclick={() => (store.theme = 'light')}>
								<Icon icon={Sun} size={13} />
								<span>Light</span>
							</button>
						</div>
					{/snippet}
				</SettingRow>

				<SettingRow title="Language" hint="Applies to UI copy and default crew responses.">
					{#snippet control()}
						<Select
							bind:value={language}
							options={[
								{ value: 'id', label: 'Bahasa Indonesia' },
								{ value: 'en', label: 'English' },
							]}
						/>
					{/snippet}
				</SettingRow>

				<SettingRow title="Timezone" hint="Used by Kala for scheduled reminders.">
					{#snippet control()}
						<Badge tone="neutral">Asia/Jakarta (WIB)</Badge>
					{/snippet}
				</SettingRow>
			</div>
		{:else if section === 'profile'}
			<div class="s-card s-pad">
				<Input label="Full name" bind:value={displayName} />
				<Input label="Username" bind:value={username} />
				<div class="s-save-row">
					<Button variant="primary" size="sm" onclick={() => store.toast('Profile saved', displayName)}>
						<span>Save changes</span>
					</Button>
				</div>
			</div>
		{:else if section === 'workspaces'}
			<div class="s-card">
				{#each store.workspaces as ws (ws.name)}
					<SettingRow title={ws.name} hint={ws.meta}>
						{#snippet control()}
							{#if store.activeWorkspace === ws.name}
								<Badge tone="accent" dot>Active</Badge>
							{:else}
								<Button variant="secondary" size="sm" onclick={() => (store.activeWorkspace = ws.name)}>
									<span>Switch</span>
								</Button>
							{/if}
						{/snippet}
					</SettingRow>
				{/each}
			</div>
		{:else if section === 'crew'}
			<div class="s-card">
				{#each store.crew as member (member.id)}
					<div class="crew-item">
						<div class="crew-id">
							<Mascot agent={member.id} size={20} live />
							<div>
								<h3>{member.name} · {member.role}</h3>
								<p>{member.specialty}</p>
							</div>
						</div>
						<Badge tone={member.status === 'working' ? 'accent' : 'neutral'} dot={member.status === 'working'}>
							{member.status === 'working' ? 'Working' : 'Ready'}
						</Badge>
					</div>
				{/each}
			</div>
		{:else if section === 'models'}
			<div class="s-card">
				<SettingRow title="Default model" hint="Used for Crew chats and App builds.">
					{#snippet control()}
						<Select
							bind:value={store.selectedModel}
							options={MODELS.map((m) => ({ value: m.id, label: `${m.label} (${m.provider})` }))}
						/>
					{/snippet}
				</SettingRow>
				<div class="s-pad-top">
					<Input label="OpenAI API key (BYOK)" bind:value={byokOpenAi} />
					<div class="s-save-row">
						<Button variant="secondary" size="sm" onclick={() => store.toast('API key verified', 'OpenAI key active')}>
							<Icon icon={KeyRound} size={13} />
							<span>Verify key</span>
						</Button>
					</div>
				</div>
			</div>
		{:else if section === 'connections'}
			<div class="s-card">
				<SettingRow title="GitHub" hint="Push full SvelteKit & Postgres repos to your account.">
					{#snippet control()}
						<Badge tone="accent" dot>Connected</Badge>
					{/snippet}
				</SettingRow>
				<SettingRow title="Google Workspace" hint="Read Drive receipts and calendar slots.">
					{#snippet control()}
						<Button variant="secondary" size="sm" onclick={() => store.toast('Google OAuth ready', 'Redirect flow ready', 'info')}>
							<span>Connect</span>
						</Button>
					{/snippet}
				</SettingRow>
			</div>
		{:else if section === 'memory'}
			<div class="s-card">
				<SettingRow title="Workspace memory" hint="Remember pricing, brand tone, and recurring contacts.">
					{#snippet control()}
						<Switch bind:checked={autoMemory} label="Toggle workspace memory" />
					{/snippet}
				</SettingRow>
				<SettingRow title="Export memory JSON" hint="Download every saved fact in portable JSON.">
					{#snippet control()}
						<Button variant="secondary" size="sm" onclick={() => store.toast('Exported memories.json', '18 facts downloaded', 'info')}>
							<Icon icon={Download} size={13} />
							<span>Download</span>
						</Button>
					{/snippet}
				</SettingRow>
			</div>
		{:else if section === 'notifications'}
			<div class="s-card">
				<SettingRow title="Needs your decision" hint="Notify immediately when a crew member pauses for input.">
					{#snippet control()}
						<Switch bind:checked={pushNeedsYou} label="Notify on crew decisions" />
					{/snippet}
				</SettingRow>
				<SettingRow title="Daily summary email" hint="Morning recap from Kala at 08:00 WIB.">
					{#snippet control()}
						<Switch bind:checked={emailDigest} label="Daily summary email" />
					{/snippet}
				</SettingRow>
			</div>
		{:else if section === 'plan'}
			<div class="s-stack">
				<PlanCard plan="Starter plan · Rp 249.000/mo" percent={62} resetDate="Resets 1 Oct" />
				<div class="s-card">
					<SettingRow title="Usage statement" hint="Transparent per-turn model and credit log.">
						{#snippet control()}
							<Button variant="secondary" size="sm" onclick={() => store.toast('Usage CSV exported', 'nomi-usage-sep-2026.csv', 'info')}>
								<Icon icon={Download} size={13} />
								<span>Export CSV</span>
							</Button>
						{/snippet}
					</SettingRow>
				</div>
			</div>
		{:else}
			<div class="s-card">
				<SettingRow title="Export full account data" hint="Repos, SQL dumps, chat history, and memories.">
					{#snippet control()}
						<Button variant="secondary" size="sm" onclick={() => store.toast('Export archive queued', 'Ready in ~15 seconds', 'info')}>
							<Icon icon={Download} size={13} />
							<span>Export all</span>
						</Button>
					{/snippet}
				</SettingRow>
				<SettingRow title="Terms & Privacy (UU PDP)" hint="Accepted 12 Sep 2026 · v2.1">
					{#snippet control()}
						<Badge tone="neutral">Signed</Badge>
					{/snippet}
				</SettingRow>
			</div>
		{/if}
	</SettingsShell>
</div>

<style>
	.settings-page {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 20px;
		max-width: 920px;
		width: 100%;
		margin: 0 auto;
		overflow-y: auto;
		padding: 0 24px 32px;
		scroll-padding-block-start: 84px;
	}

	.s-head {
		position: sticky;
		top: 0;
		z-index: 20;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 20px 0 14px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-bg) 90%, transparent);
		backdrop-filter: blur(12px);
	}

	.s-head h1 {
		margin: 0;
		font-size: 22px;
		font-weight: 600;
		letter-spacing: -0.02em;
	}

	.s-head p {
		margin: 4px 0 0;
		font-size: 13.5px;
		color: var(--nv-text-2);
	}

	.s-head-actions {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.s-stack {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.s-card {
		display: flex;
		flex-direction: column;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.s-pad {
		gap: 14px;
		padding: 16px;
	}

	.s-pad-top {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 14px 16px 16px;
	}

	.s-save-row {
		display: flex;
		justify-content: flex-end;
	}

	.theme-switch {
		display: flex;
		gap: 4px;
		padding: 3px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.theme-switch button {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 28px;
		padding: 0 10px;
		border-radius: 6px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		cursor: pointer;
	}

	.theme-switch button[data-active='true'] {
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 600;
	}

	.crew-item {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 13px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.crew-item:last-child {
		border-bottom: 0;
	}

	.crew-id {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.crew-id h3 {
		margin: 0;
		font-size: 13.5px;
		font-weight: 600;
	}

	.crew-id p {
		margin: 2px 0 0;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	@media (max-width: 768px) {
		.settings-page {
			padding: 0 16px 24px;
			gap: 14px;
		}

		.s-head {
			padding: 14px 0 12px;
		}

		.s-head h1 {
			font-size: 20px;
		}
	}
</style>
