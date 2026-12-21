<script lang="ts">
	import { UserPlus, X } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import type { ConfigSection } from '$lib/admin/api';
	import { sectionLabel } from '$lib/admin/configuration';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Segmented from '$lib/ds/inputs/Segmented.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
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

	const label = $derived(sectionLabel(section.name));
	const savedMode = $derived<SupportMode>(parseMode(section.fields.find((f) => f.name === 'mode')?.value));
	const savedWhitelist = $derived<string[]>(parseWhitelist(section.fields.find((f) => f.name === 'whitelist')?.value));

	const initialMode = () => parseMode(section.fields.find((f) => f.name === 'mode')?.value);
	const initialWhitelist = () => parseWhitelist(section.fields.find((f) => f.name === 'whitelist')?.value);

	let mode = $state<SupportMode>(initialMode());
	let whitelist = $state<string[]>(initialWhitelist());
	let emailById = $state<Record<string, string>>({});
	let query = $state('');
	let results = $state<UserOption[]>([]);
	let searching = $state(false);
	let saving = $state(false);
	let fetchedInitial = $state(false);
	let searchTimer: ReturnType<typeof setTimeout> | undefined;

	const modeOptions = $derived([
		{ value: 'off', label: m.admin_cfg_support_mode_off() },
		{ value: 'whitelist', label: m.admin_cfg_support_mode_whitelist() },
		{ value: 'on', label: m.admin_cfg_support_mode_on() },
	]);

	const modeLabel = (value: SupportMode) => {
		if (value === 'on') return m.admin_cfg_support_status_on();
		if (value === 'whitelist') return m.admin_cfg_support_status_whitelist({ count: String(whitelist.length) });
		return m.admin_cfg_support_status_off();
	};

	const statusLabel = $derived(
		savedMode === 'on'
			? m.admin_cfg_support_status_on()
			: savedMode === 'whitelist'
				? m.admin_cfg_support_status_whitelist({ count: String(savedWhitelist.length) })
				: m.admin_cfg_support_status_off(),
	);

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

	$effect(() => {
		if (canManage && mode === 'whitelist' && !fetchedInitial) {
			fetchedInitial = true;
			void searchUsers('');
		}
	});

	$effect(() => {
		return () => clearTimeout(searchTimer);
	});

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
		mode = parseMode(next);
	}
</script>

{#snippet footer()}
	<Button variant="inverse" label={m.admin_save()} type="submit" loading={saving} />
{/snippet}

<form
	method="POST"
	action="?/save"
	use:enhance={() => {
		saving = true;
		return async ({ update }) => {
			saving = false;
			await update({ reset: false });
		};
	}}
>
	<input type="hidden" name="section" value={section.name} />
	<input type="hidden" name="value_mode" value={mode} />
	<input type="hidden" name="value_whitelist" value={whitelist.join(',')} />

	<FormSection title={label.title} description={label.description} footer={canManage ? footer : undefined}>
		{#snippet aside()}
			<Status kind={savedMode === 'off' ? 'idle' : 'live'} label={statusLabel} />
		{/snippet}

		<div class="flex flex-col gap-3 rounded-sm border border-border bg-surface p-3.5 sm:flex-row sm:items-center sm:justify-between sm:gap-4">
			<div class="flex min-w-0 flex-1 flex-col gap-1">
				<span class="text-ui font-medium text-text">{m.admin_cfg_support_mode_label()}</span>
				<p class="text-caption text-text-3">
					{#if mode === 'on'}
						{m.admin_cfg_support_desc_on()}
					{:else if mode === 'whitelist'}
						{m.admin_cfg_support_status_whitelist({ count: String(whitelist.length) })}
					{:else}
						{m.admin_cfg_support_desc_off()}
					{/if}
				</p>
			</div>

			{#if canManage}
				<Segmented label={m.admin_cfg_support_mode_label()} options={modeOptions} value={mode} surface="bg" onchange={selectMode} />
			{:else}
				<Tag kind={mode === 'off' ? 'neutral' : 'go'} label={modeLabel(mode)} />
			{/if}
		</div>

		{#if mode === 'whitelist'}
			<div class="flex flex-col gap-3 rounded-sm border border-border bg-surface p-3.5">
				<div class="flex flex-col gap-1.5">
					<span class="text-caption font-medium text-text-2">
						{m.admin_cfg_support_whitelist_count({ count: String(whitelist.length) })}
					</span>
					{#if whitelist.length === 0}
						<p class="text-caption text-text-3">
							{canManage ? m.admin_cfg_support_whitelist_empty() : m.admin_cfg_support_whitelist_readonly_empty()}
						</p>
					{:else}
						<div class="flex flex-wrap gap-1.5">
							{#each whitelist as id (id)}
								<span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-bg px-2.5 py-1 text-caption text-text">
									<span class="max-w-52 truncate font-mono">{emailById[id] ?? id}</span>
									{#if canManage}
										<button
											type="button"
											aria-label="{m.admin_cfg_support_remove_user()} {emailById[id] ?? id}"
											class="inline-flex size-6 cursor-pointer items-center justify-center rounded-full text-text-3 hover:text-text pointer-coarse:size-8"
											onclick={() => removeUser(id)}
										>
											<X size={13} />
										</button>
									{/if}
								</span>
							{/each}
						</div>
					{/if}
				</div>

				{#if canManage}
					<div class="flex flex-col gap-2 border-t border-border pt-3">
						<TextField
							label={m.admin_cfg_support_search_label()}
							placeholder={m.admin_cfg_support_search_placeholder()}
							bind:value={query}
							oninput={onQueryInput}
							autocomplete="off"
						/>
						<div class="max-h-56 overflow-y-auto rounded-xs border border-border bg-bg">
							{#if searching}
								<p class="px-3 py-2 text-caption text-text-3">{m.admin_cfg_support_searching()}</p>
							{:else if results.length === 0}
								<p class="px-3 py-2 text-caption text-text-3">{m.admin_cfg_support_search_empty()}</p>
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
												<Tag kind="go" label={m.admin_cfg_support_added()} />
											{:else}
												<Button
													label={m.admin_cfg_support_add()}
													aria-label="{m.admin_cfg_support_add()} {user.email}"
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
				{/if}
			</div>
		{/if}

		{#if feedback}
			<Notice
				kind={feedback.ok ? 'success' : 'error'}
				text={feedback.ok ? m.admin_config_saved() : m.admin_config_save_failed()}
				detail={!feedback.ok ? feedback.detail : undefined}
			/>
		{/if}
	</FormSection>
</form>
