<script lang="ts">
	import { enhance } from '$app/forms';
	import Button from '$lib/ui/primitives/Button.svelte';
	import AgentSetup from '$refs/components/AgentSetup.svelte';
	import CopyBox from '$refs/components/CopyBox.svelte';
	import ListPage from '$refs/components/ListPage.svelte';
	import OneFieldForm from '$refs/components/OneFieldForm.svelte';
	import SiteShell from '$refs/components/SiteShell.svelte';

	let { data, form } = $props();

	let invited = $state<{ email: string; link: string }>();
</script>

<svelte:head><title>People · Sora references</title></svelte:head>

<SiteShell>
	<ListPage title="People">
		{#if data.people}
			<div class="team">
				{#if data.canInvite}
					<OneFieldForm
						action="?/invite"
						type="email"
						name="email"
						label="Email"
						button="Make invite link"
						value={form?.email}
						error={form?.inviteProblem}
						onresult={(result) => {
							if (result.type === 'success') invited = { email: result.data?.invited, link: result.data?.link };
						}}
					/>
					{#if invited}
						<CopyBox code={invited.link} button="Copy link">
							<p role="status">Send this link to {invited.email}. It works once, for 7 days, and is shown only now.</p>
						</CopyBox>
					{/if}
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
			</div>
		{/if}
		<AgentSetup keys={data.keys} address={data.mcpAddress} isAdmin={data.people !== null} name={form?.agent} problem={form?.agentProblem} />
	</ListPage>
</SiteShell>

<style>
	.team {
		margin-bottom: 40px;
	}
</style>
