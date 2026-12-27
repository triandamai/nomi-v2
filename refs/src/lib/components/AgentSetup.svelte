<script lang="ts">
	import { enhance } from '$app/forms';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import CopyBox from '$refs/components/CopyBox.svelte';
	import OneFieldForm from '$refs/components/OneFieldForm.svelte';
	import { waysToConnect } from '$refs/connect-agent';
	import type { AgentKey } from '$server/agent-keys';

	type Props = { keys: AgentKey[]; address: string; isAdmin: boolean; name?: string; problem?: string };
	let { keys, address, isAdmin, name, problem }: Props = $props();

	let newKey = $state('');
	let newKeyFills = $state(false);
	let tool = $state('claude');
	let canAdd = $state(true);
	let canFill = $state(false);

	const ways = $derived(newKey ? waysToConnect(address, newKey) : []);
	const way = $derived(ways.find(({ value }) => value === tool));
	const rightsOf = (key: AgentKey) => (key.canFill ? 'Fills the library' : key.canAdd ? 'Searches and adds' : 'Searches only');
	const day = new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short', year: 'numeric' });

	function statusOf({ off, lastUsedAt, uses }: AgentKey): string {
		if (off) return 'Turned off';
		if (!lastUsedAt) return 'Not connected yet';
		return `${uses.toLocaleString('en')} ${uses === 1 ? 'request' : 'requests'}, last on ${day.format(lastUsedAt)}`;
	}
</script>

<section aria-labelledby="agents">
	<h2 id="agents">Agents</h2>
	<p class="about">Connect Claude Code, Codex, Cursor or any agent that uses MCP. There is no limit on searches.</p>

	<OneFieldForm
		action="?/connect"
		name="agent"
		label="Agent name"
		button="Connect"
		placeholder="Claude Code"
		value={name}
		error={problem}
		onresult={(result) => {
			if (result.type !== 'success') return;
			newKey = result.data?.key;
			newKeyFills = result.data?.canFill;
			canAdd = true;
			canFill = false;
		}}
	>
		<Checkbox name="can-add" value="yes" label="Can add designs. Each one waits for your check." bind:checked={canAdd} />
		{#if isAdmin}
			<Checkbox name="can-fill" value="yes" label="Can fill the library from a computer. Nothing waits for a check." bind:checked={canFill} />
		{/if}
	</OneFieldForm>

	{#if newKeyFills}
		<CopyBox code={`REFS_FILL_KEY=${newKey}`} button="Copy line">
			<p role="status">Put this line in the settings file on your computer. It is shown only once.</p>
		</CopyBox>
	{:else if way}
		<CopyBox code={way.code}>
			<p role="status">Copy this now, because the key inside is shown only once.</p>
			<Segmented options={ways} bind:value={tool} ariaLabel="Where the agent runs" size="sm" />
			<p>{way.where}</p>
		</CopyBox>
	{/if}

	{#if keys.length}
		<ul>
			{#each keys as key (key.id)}
				<li>
					<div>
						<strong>{key.name}</strong>
						<span>{key.madeBy} · {rightsOf(key)} · {statusOf(key)}</span>
					</div>
					{#if !key.off}
						<form method="POST" action="?/disconnect" use:enhance>
							<Button type="submit" size="sm" name="id" value={String(key.id)} ariaLabel="Turn off {key.name}">Turn off</Button>
						</form>
					{/if}
				</li>
			{/each}
		</ul>
	{:else}
		<p class="about">No agent is connected yet.</p>
	{/if}
</section>

<style>
	h2 {
		margin: 0;
		font-size: var(--nv-text-lg);
		font-weight: var(--nv-weight-medium);
	}

	.about {
		margin: 4px 0 20px;
		color: var(--nv-text-2);
		font-size: var(--nv-text-body);
	}
</style>
