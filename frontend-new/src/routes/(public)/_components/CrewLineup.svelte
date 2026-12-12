<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';

	const crew: { id: CrewId; name: string; role: string; does: string }[] = [
		{ id: 'nomi', name: 'Nomi', role: m.waitlist_crew_nomi_role(), does: m.waitlist_crew_nomi_does() },
		{ id: 'koda', name: 'Koda', role: m.waitlist_crew_koda_role(), does: m.waitlist_crew_koda_does() },
		{ id: 'dana', name: 'Dana', role: m.waitlist_crew_dana_role(), does: m.waitlist_crew_dana_does() },
		{ id: 'kala', name: 'Kala', role: m.waitlist_crew_kala_role(), does: m.waitlist_crew_kala_does() },
		{ id: 'sora', name: 'Sora', role: m.waitlist_crew_sora_role(), does: m.waitlist_crew_sora_does() },
		{ id: 'rena', name: 'Rena', role: m.waitlist_crew_rena_role(), does: m.waitlist_crew_rena_does() },
	];
</script>

<ul class="cl">
	{#each crew as member (member.id)}
		<li class="cl-member">
			<Mascot agent={member.id} size={96} />
			<span class="cl-name">{member.name}</span>
			<span class="cl-role">{member.role}</span>
			<span class="cl-does">{member.does}</span>
		</li>
	{/each}
</ul>

<style>
	.cl {
		display: grid;
		grid-template-columns: repeat(6, minmax(0, 1fr));
		gap: 40px 16px;
		width: min(1000px, 100% - 2 * var(--ps-gutter));
		margin: 0 auto;
		padding: 0;
		list-style: none;
	}

	.cl-member {
		display: flex;
		min-width: 0;
		flex-direction: column;
		align-items: center;
		text-align: center;
	}

	.cl-name {
		margin-top: 14px;
		font-size: 16px;
		font-weight: 600;
		letter-spacing: -0.01em;
	}

	.cl-role {
		margin-top: 2px;
		color: var(--nv-accent-text);
		font-size: 13.5px;
		font-weight: 500;
	}

	.cl-does {
		max-width: 20ch;
		margin-top: 8px;
		color: var(--nv-text-3);
		font-size: 13.5px;
		line-height: 1.45;
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	@media (max-width: 900px) {
		.cl {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}
	}

	@media (max-width: 359px) {
		.cl {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
</style>
