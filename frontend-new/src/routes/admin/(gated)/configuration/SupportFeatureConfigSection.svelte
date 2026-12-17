<script lang="ts">
	import { Settings2, UserPlus, X } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import type { ConfigSection } from '$lib/admin/api';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Segmented from '$lib/ds/inputs/Segmented.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Dialog from '$lib/ds/overlays/Dialog.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';

	type SaveFeedback = { ok: true } | { ok: false; detail?: string } | null;
	type SupportMode = 'off' | 'whitelist' | 'on';
	type UserOption = { id: string; email: string };

	type Props = {
		section: ConfigSection;
		canManage: boolean;
		feedback: SaveFeedback;
	};
	let { section, canManage, feedback }: Props = $props();

	const parseMode = (raw: string | null | undefined): SupportMode => {
		const v = (raw ?? '').trim().toLowerCase();
		return v === 'on' || v === 'whitelist' ? v : 'off';
	};

	const parseWhitelist = (raw: string | null | undefined): string[] =>
		(raw ?? '')
			.split(/[\s,]+/)
			.map((id) => id.trim())
			.filter(Boolean);

	const savedMode = $derived<SupportMode>(parseMode(section.fields.find((f) => f.name === 'mode')?.value));
	const savedWhitelist = $derived<string[]>(parseWhitelist(section.fields.find((f) => f.name === 'whitelist')?.value));

	let open = $state(false);
	let mode = $state<SupportMode>('off');
	let whitelist = $state<string[]>([]);
	let emailById = $state<Record<string, string>>({});
	let query = $state('');
	let results = $state<UserOption[]>([]);
	let searching = $state(false);
	let saving = $state(false);
	let searchTimer: ReturnType<typeof setTimeout> | undefined;

	const modeOptions = [
		{ value: 'off', label: 'Off' },
		{ value: 'whitelist', label: 'Whitelist' },
		{ value: 'on', label: 'On (all users)' },
	];

	const statusLabel = $derived(
		savedMode === 'on'
			? 'On for all users'
			: savedMode === 'whitelist'
				? `Whitelist (${savedWhitelist.length} ${savedWhitelist.length === 1 ? 'user' : 'users'})`
				: 'Off',
	);

	function openDialog() {
		mode = savedMode;
		whitelist = [...savedWhitelist];
		query = '';
		results = [];
		open = true;
		if (mode === 'whitelist') {
			void searchUsers('');
		}
	}

	async function searchUsers(term: string) {
		searching = true;
		try {
			const res = await fetch(`/admin/configuration/users?query=${encodeURIComponent(term)}`);
			if (!res.ok) return;
			const data = (await res.json()) as { users: UserOption[] };
			results = data.users ?? [];
			const nextMap = { ...emailById };
			for (const u of results) nextMap[u.id] = u.email;
			emailById = nextMap;
		} finally {
			searching = false;
		}
	}

	function onQueryInput(next: string) {
		query = next;
		clearTimeout(searchTimer);
		searchTimer = setTimeout(() => void searchUsers(next), 250);
	}

	function addUser(u: UserOption) {
		if (!whitelist.includes(u.id)) {
			whitelist = [...whitelist, u.id];
		}
		emailById = { ...emailById, [u.id]: u.email };
	}

	function removeUser(id: string) {
		whitelist = whitelist.filter((item) => item !== id);
	}

	function selectMode(next: string) {
		const parsed = parseMode(next);
		mode = parsed;
		if (parsed === 'whitelist' && results.length === 0) {
			void searchUsers(query);
		}
	}
</script>

<FormSection
	title="Support feature"
	description="Control who can create workspace support API keys with GenUI catalogs, custom knowledge bases, and webhook delivery."
>
	{#snippet aside()}
		<Status kind={savedMode === 'off' ? 'idle' : 'live'} label={statusLabel} />
	{/snippet}

	<div class="flex flex-wrap items-center justify-between gap-4 rounded-sm border border-border bg-surface p-3.5">
		<div class="flex flex-col gap-1">
			<div class="flex flex-wrap items-center gap-2">
				<span class="text-ui font-medium text-text">Workspace support keys</span>
				<Tag kind={savedMode === 'off' ? 'neutral' : 'go'} label={statusLabel} />
			</div>
			<p class="text-caption text-text-3">
				{#if savedMode === 'on'}
					All workspace owners and admins can generate support keys billed to their account.
				{:else if savedMode === 'whitelist'}
					Only whitelisted accounts can generate support keys in their workspace settings.
				{:else}
					Disabled for workspace settings. Platform admin support keys remain unaffected.
				{/if}
			</p>
		</div>

		{#if canManage}
			<Button label="Open config" variant="secondary" iconStart={Settings2} onclick={openDialog} />
		{/if}
	</div>

	{#if feedback}
		<Notice
			kind={feedback.ok ? 'success' : 'error'}
			text={feedback.ok ? m.admin_config_saved() : m.admin_config_save_failed()}
			detail={!feedback.ok ? feedback.detail : undefined}
		/>
	{/if}
</FormSection>

<Dialog
	bind:open
	wide
	title="Support feature configuration"
	description="Choose whether workspace support keys are off, limited to whitelisted users, or enabled for everyone."
>
	<form
		id="support-feature-config-form"
		method="POST"
		action="?/save"
		class="flex flex-col gap-4 pt-2"
		use:enhance={() => {
			saving = true;
			return async ({ result, update }) => {
				saving = false;
				await update({ reset: false });
				if (result.type === 'success') open = false;
			};
		}}
	>
		<input type="hidden" name="section" value={section.name} />
		<input type="hidden" name="value_mode" value={mode} />
		<input type="hidden" name="value_whitelist" value={whitelist.join(',')} />

		<div class="flex flex-col gap-2">
			<span class="text-caption font-medium text-text-2">Availability mode</span>
			<Segmented label="Support feature mode" options={modeOptions} value={mode} surface="bg" onchange={selectMode} />
		</div>

		{#if mode === 'whitelist'}
			<div class="flex flex-col gap-3 rounded-sm border border-border bg-surface p-3">
				<div class="flex flex-col gap-1.5">
					<span class="text-caption font-medium text-text-2">Whitelisted users ({whitelist.length})</span>
					{#if whitelist.length === 0}
						<p class="text-caption text-text-3">No users whitelisted yet. Search below to add users.</p>
					{:else}
						<div class="flex flex-wrap gap-1.5">
							{#each whitelist as id (id)}
								<span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-bg px-2.5 py-1 text-caption text-text">
									<span class="max-w-52 truncate font-mono">{emailById[id] ?? id}</span>
									<button
										type="button"
										aria-label="Remove user"
										class="inline-flex cursor-pointer text-text-3 hover:text-text"
										onclick={() => removeUser(id)}
									>
										<X size={13} />
									</button>
								</span>
							{/each}
						</div>
					{/if}
				</div>

				<div class="flex flex-col gap-2 border-t border-border pt-3">
					<TextField
						label="Search users by email"
						placeholder="Type an email address..."
						bind:value={query}
						oninput={onQueryInput}
						autocomplete="off"
					/>
					<div class="max-h-44 overflow-y-auto rounded-xs border border-border bg-bg">
						{#if searching}
							<p class="px-3 py-2 text-caption text-text-3">Searching…</p>
						{:else if results.length === 0}
							<p class="px-3 py-2 text-caption text-text-3">No matching users found.</p>
						{:else}
							<ul class="divide-y divide-border">
								{#each results as user (user.id)}
									{@const added = whitelist.includes(user.id)}
									<li class="flex items-center justify-between gap-2 px-3 py-2">
										<div class="min-w-0">
											<p class="truncate text-caption font-medium text-text">{user.email}</p>
											<p class="truncate font-mono text-label text-text-3">{user.id}</p>
										</div>
										{#if added}
											<Tag kind="go" label="Added" />
										{:else}
											<Button
												label="Add"
												variant="secondary"
												iconStart={UserPlus}
												onclick={() => addUser(user)}
											/>
										{/if}
									</li>
								{/each}
							</ul>
						{/if}
					</div>
				</div>
			</div>
		{:else if mode === 'on'}
			<p class="text-caption text-text-3">
				Every user who owns or administers a workspace will see the Support integration section in their workspace settings.
			</p>
		{:else}
			<p class="text-caption text-text-3">
				The Support integration section will be hidden from all workspace settings and org key creation will be disabled.
			</p>
		{/if}
	</form>

	{#snippet actions()}
		<Button variant="secondary" label={m.action_cancel()} onclick={() => (open = false)} />
		<Button
			variant="inverse"
			label={m.admin_save()}
			loading={saving}
			onclick={() => {
				const form = document.getElementById('support-feature-config-form') as HTMLFormElement | null;
				form?.requestSubmit();
			}}
		/>
	{/snippet}
</Dialog>
