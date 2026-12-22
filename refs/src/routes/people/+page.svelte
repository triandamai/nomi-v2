<script lang="ts">
	import { enhance } from '$app/forms';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import TopBar from '$lib/ui/shells/TopBar.svelte';
	import ListPage from '$refs/components/ListPage.svelte';
	import SiteShell from '$refs/components/SiteShell.svelte';

	let { data, form } = $props();

	let copied = $state(false);
	let inviting = $state(false);

	async function copy(link: string) {
		await navigator.clipboard.writeText(link);
		copied = true;
	}
</script>

<svelte:head><title>People · Sora references</title></svelte:head>

<SiteShell>
	{#snippet topbar(menu)}
		<TopBar surface="transparent">{#snippet trailing()}{@render menu()}{/snippet}</TopBar>
	{/snippet}
	<ListPage title="People" about="Only people here can see the library.">
		<form
			class="invite"
			method="POST"
			action="?/invite"
			use:enhance={() => {
				inviting = true;
				return async ({ update }) => {
					await update();
					inviting = copied = false;
				};
			}}
		>
			<Input type="email" name="email" label="Email" autocomplete="off" value={form?.email ?? ''} error={form?.problem} required />
			<Button type="submit" loading={inviting}>Make invite link</Button>
		</form>
		{#if form?.link}
			<div class="link" role="status">
				<p>Send this link to {form.invited}. It works once, for 7 days, and is shown only now.</p>
				<code>{form.link}</code>
				<Button size="sm" onclick={() => copy(form.link)}>{copied ? 'Copied' : 'Copy link'}</Button>
			</div>
		{/if}
		<ul>
			{#each data.people as person (person.id)}
				<li>
					<div><strong>{person.name}</strong><span>{person.email}{person.role === 'admin' ? ' · Admin' : ''}{person.disabled ? ' · Turned off' : ''}</span></div>
					{#if person.id !== data.ownId}
						<form method="POST" action="?/access" use:enhance>
							<input type="hidden" name="id" value={person.id} />
							<Button type="submit" size="sm" name="disabled" value={String(!person.disabled)} ariaLabel="{person.disabled ? 'Turn on' : 'Turn off'} {person.name}">
								{person.disabled ? 'Turn on' : 'Turn off'}
							</Button>
						</form>
					{/if}
				</li>
			{/each}
		</ul>
	</ListPage>
</SiteShell>

<style>
	.invite {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-start;
		gap: 8px;
		margin-bottom: 24px;
	}

	.invite > :global(:last-child) {
		margin-top: 23px;
	}

	.invite > :global(:first-child) {
		flex: 1 1 240px;
	}

	.link {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 12px;
		margin-bottom: 24px;
		padding: 16px;
		border-radius: var(--nv-r-md);
		background: var(--nv-accent-soft);
		font-size: var(--nv-text-body);
	}

	.link p {
		margin: 0;
	}

	code {
		overflow-wrap: anywhere;
		font-size: var(--nv-text-meta);
	}

	@media (max-width: 480px) {
		.invite > :global(:last-child) {
			margin-top: 0;
		}
	}
</style>
