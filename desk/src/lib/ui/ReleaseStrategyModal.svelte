<script lang="ts">
	import { X } from '@lucide/svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import Pill from './Pill.svelte';

	type Props = { open: boolean; onclose: () => void };
	let { open, onclose }: Props = $props();

	const titleId = $props.id();
	const TAG = 'inline-flex h-4.5 w-fit shrink-0 items-center gap-1 rounded-xs px-1.5 font-mono text-label tracking-label whitespace-nowrap uppercase';
	const CARD = 'rounded-md border border-border bg-surface p-3.5';
	const STEPS = [
		{ title: 'Select app', body: 'Pick Nomi, Desk, Native app, Refs, or Gallery so tags and deploy workflows stay separate.' },
		{ title: 'Select branch', body: 'Pick Staging (staging/*) or Release (release/*) and the branch to tag. Refs only has Release.' },
		{ title: 'Choose variant', body: 'Once a version is in production, pick Patch (.patchN) or Hotfix (.hotfixN). For Native, pick Release or Debug and a version.' },
		{ title: 'Approve and publish', body: 'Review the generated notes, collect production approvals, publish, and watch the pipeline here.' },
	];
	const TRACKS = [
		{ app: 'Nomi', tone: 'bg-accent-bg text-accent', staging: 'vX.Y.Z-stagingN', production: 'vX.Y.Z · .patchN · .hotfixN', workflow: 'staging.yml / release.yml', extra: 'Initial production cuts staging/X.Y.(Z+1) and is marked Latest' },
		{ app: 'Desk', tone: 'bg-crew-tara-bg text-crew-tara-ink', staging: 'desk-vX.Y.Z-stagingN', production: 'desk-vX.Y.Z · .patchN · .hotfixN', workflow: 'desk-release.yml', extra: 'No next staging branch · never Latest' },
		{ app: 'Native', tone: 'bg-crew-iris-bg text-crew-iris-ink', staging: 'native-vX.Y.Z-stagingN[-debug]', production: 'native-vX.Y.Z[-debug]', workflow: 'native-release.yml', extra: 'No next staging branch · never Latest' },
		{ app: 'Refs', tone: 'bg-crew-sora-bg text-crew-sora-ink', staging: 'No staging site', production: 'refs-vX.Y.Z · .patchN · .hotfixN', workflow: 'refs-release.yml', extra: 'Also deployed by every Nomi production release' },
		{ app: 'Gallery', tone: 'bg-crew-dana-bg text-crew-dana-ink', staging: 'gallery-vX.Y.Z-stagingN', production: 'gallery-vX.Y.Z · .patchN · .hotfixN', workflow: 'gallery-release.yml', extra: 'Also deployed by every Nomi release' },
	];

	function modal(d: HTMLDialogElement) {
		d.showModal();
	}
</script>

{#snippet heading(eyebrow: string, title: string, lead?: string)}
	<div class="mb-3 flex flex-col gap-1">
		<span class="font-mono text-caption tracking-label text-text-3 uppercase">{eyebrow}</span>
		<h3 class="text-ui font-semibold text-text">{title}</h3>
		{#if lead}<p class="text-caption leading-normal text-text-2">{lead}</p>{/if}
	</div>
{/snippet}

{#if open}
	<dialog
		use:modal
		aria-labelledby={titleId}
		{onclose}
		onclick={(e) => e.target === e.currentTarget && onclose()}
		class="m-auto max-h-[88dvh] w-[min(960px,calc(100vw-2rem))] max-w-full bg-transparent p-0 text-text backdrop:bg-overlay"
	>
		<div class="flex max-h-[88dvh] flex-col overflow-hidden rounded-md border border-border-strong bg-bg shadow-float">
			<div class="flex shrink-0 items-start justify-between gap-4 border-b border-border bg-surface px-5 py-4">
				<div class="flex min-w-0 flex-col gap-0.5">
					<h2 id={titleId} class="text-heading font-semibold text-text">Release strategy</h2>
					<p class="text-caption text-text-2">One monorepo, five release tracks managed in Desk. No manual tags.</p>
				</div>
				<div class="flex shrink-0 items-center gap-1.5">
					<span class="hidden items-center gap-1.5 sm:flex">
						<Pill tone="go" label="Nomi" />
						<span class={[TAG, 'bg-crew-tara-bg text-crew-tara-ink']}><span aria-hidden="true" class="size-1.25 rounded-full bg-current"></span>Desk</span>
						<span class={[TAG, 'bg-crew-iris-bg text-crew-iris-ink']}><span aria-hidden="true" class="size-1.25 rounded-full bg-current"></span>Native</span>
						<span class={[TAG, 'bg-crew-sora-bg text-crew-sora-ink']}><span aria-hidden="true" class="size-1.25 rounded-full bg-current"></span>Refs</span>
						<span class={[TAG, 'bg-crew-dana-bg text-crew-dana-ink']}><span aria-hidden="true" class="size-1.25 rounded-full bg-current"></span>Gallery</span>
					</span>
					<IconButton icon={X} label="Close" variant="ghost" onclick={onclose} />
				</div>
			</div>

			<div class="flex min-h-0 flex-1 flex-col gap-7 overflow-y-auto px-5 py-5">
				<section>
					{@render heading('01 · Branch lifecycle', 'Golden main, staging candidates, and the next staging branch', 'Cutting a branch deploys nothing. PRs target the newest staging branch from .github/scripts/pr-base.sh.')}
					<div class="overflow-x-auto rounded-md border border-border bg-surface p-3.5">
						<svg class="block h-auto w-full min-w-[660px]" viewBox="0 0 760 226" role="img" aria-label="main, staging/0.1.37, release/0.1.37 with hotfix and patch follow-ups, and the auto-created staging/0.1.38">
							<rect x="12" y="16" width="124" height="26" rx="6" fill="var(--nm-surface-2)" stroke="var(--nm-border-strong)" />
							<text x="74" y="33" text-anchor="middle" font-size="12" class="mono" font-weight="600" fill="var(--nm-text)">main</text>
							<rect x="12" y="72" width="124" height="26" rx="6" fill="var(--nm-accent-bg)" stroke="var(--nm-accent)" />
							<text x="74" y="89" text-anchor="middle" font-size="12" class="mono" font-weight="600" fill="var(--nm-accent)">staging/0.1.37</text>
							<rect x="12" y="128" width="124" height="26" rx="6" fill="var(--nm-surface-2)" stroke="var(--nm-border-strong)" />
							<text x="74" y="145" text-anchor="middle" font-size="12" class="mono" font-weight="600" fill="var(--nm-text)">release/0.1.37</text>
							<rect x="12" y="180" width="124" height="26" rx="6" fill="var(--crew-tara-bg)" stroke="var(--crew-tara-ink)" stroke-dasharray="4 3" />
							<text x="74" y="197" text-anchor="middle" font-size="12" class="mono" font-weight="600" fill="var(--crew-tara-ink)">staging/0.1.38</text>

							<line x1="150" y1="29" x2="742" y2="29" stroke="var(--nm-text-3)" stroke-width="2" />
							<line x1="208" y1="85" x2="466" y2="85" stroke="var(--nm-accent)" stroke-width="2" />
							<line x1="478" y1="141" x2="742" y2="141" stroke="var(--nm-text)" stroke-width="2" />
							<line x1="556" y1="193" x2="742" y2="193" stroke="var(--crew-tara-ink)" stroke-width="2" stroke-dasharray="6 4" />
							<path d="M 176 29 C 194 29, 192 85, 208 85" fill="none" stroke="var(--nm-accent)" stroke-width="2" />
							<path d="M 444 85 C 462 85, 462 141, 478 141" fill="none" stroke="var(--nm-text)" stroke-width="2" />
							<path d="M 504 141 C 530 141, 528 193, 556 193" fill="none" stroke="var(--crew-tara-ink)" stroke-width="2" stroke-dasharray="5 3" />

							<line x1="290" y1="29" x2="290" y2="85" stroke="var(--nm-border-strong)" stroke-width="1.5" stroke-dasharray="3 2" />
							<text x="300" y="57" font-size="12" fill="var(--nm-text-3)">PRs</text>
							<circle cx="176" cy="29" r="5" fill="var(--nm-text)" />
							<circle cx="290" cy="29" r="5" fill="var(--nm-text)" />
							<text x="530" y="19" text-anchor="middle" font-size="12" fill="var(--nm-text-3)">Golden branch · stays releasable</text>

							<circle cx="290" cy="85" r="5" fill="var(--nm-accent)" />
							<rect x="225" y="96" width="130" height="22" rx="4" fill="var(--nm-accent-bg)" stroke="var(--nm-accent)" />
							<text x="290" y="111" text-anchor="middle" font-size="12" class="mono" fill="var(--nm-accent)">v0.1.37-staging1</text>
							<circle cx="414" cy="85" r="5" fill="var(--crew-tara-ink)" />
							<rect x="336" y="49" width="156" height="22" rx="4" fill="var(--crew-tara-bg)" stroke="var(--crew-tara-ink)" />
							<text x="414" y="64" text-anchor="middle" font-size="12" class="mono" fill="var(--crew-tara-ink)">desk-v0.1.37-staging1</text>

							<circle cx="504" cy="141" r="6" fill="var(--nm-accent)" />
							<rect x="468" y="102" width="72" height="22" rx="4" fill="var(--nm-accent-bg)" stroke="var(--nm-accent)" />
							<text x="504" y="117" text-anchor="middle" font-size="12" class="mono" font-weight="600" fill="var(--nm-accent)">v0.1.37</text>
							<circle cx="612" cy="141" r="5" fill="var(--nm-danger)" />
							<rect x="554" y="102" width="116" height="22" rx="4" fill="var(--nm-danger-bg)" stroke="var(--nm-danger-border)" />
							<text x="612" y="117" text-anchor="middle" font-size="12" class="mono" fill="var(--nm-danger)">v0.1.37.hotfix1</text>
							<circle cx="710" cy="141" r="5" fill="var(--nm-warning)" />
							<rect x="644" y="152" width="110" height="22" rx="4" fill="var(--nm-warning-bg)" stroke="var(--nm-warning)" />
							<text x="699" y="167" text-anchor="middle" font-size="12" class="mono" fill="var(--nm-warning)">v0.1.37.patch1</text>

							<rect x="156" y="180" width="374" height="26" rx="6" fill="var(--crew-tara-bg)" stroke="var(--crew-tara-ink)" />
							<text x="343" y="197" text-anchor="middle" font-size="12" fill="var(--crew-tara-ink)">Auto-cut on initial v0.1.37 production (follow-ups skip)</text>
							<circle cx="572" cy="193" r="5" fill="var(--crew-tara-ink)" />
							<text x="662" y="216" text-anchor="middle" font-size="12" fill="var(--nm-text-3)">Next PRs merge here</text>
						</svg>
					</div>
				</section>

				<section>
					{@render heading('02 · Pipeline routing', 'One workflow for each tag prefix', 'A Desk, Native, Refs, or Gallery release never deploys the backend or web app. A Nomi release deploys Refs (production only) and Gallery too.')}
					<div class="overflow-x-auto rounded-md border border-border bg-surface p-3.5">
						<svg class="block h-auto w-full min-w-[660px]" viewBox="0 0 760 342" role="img" aria-label="Desk releases route Nomi, Desk, Native, Refs, and Gallery tags to separate workflows">
							<rect x="12" y="18" width="136" height="310" rx="10" fill="var(--nm-surface-2)" stroke="var(--nm-border-strong)" />
							<text x="80" y="160" text-anchor="middle" font-size="14" font-weight="600" fill="var(--nm-text)">Desk</text>
							<text x="80" y="178" text-anchor="middle" font-size="13" font-weight="600" fill="var(--nm-text)">Releases</text>
							<text x="80" y="196" text-anchor="middle" font-size="12" fill="var(--nm-text-3)">Tags and notes</text>
							<path d="M 148 45 L 184 45" fill="none" stroke="var(--nm-accent)" stroke-width="2" />
							<path d="M 148 109 L 184 109" fill="none" stroke="var(--crew-tara-ink)" stroke-width="2" />
							<path d="M 148 173 L 184 173" fill="none" stroke="var(--crew-iris-ink)" stroke-width="2" />
							<path d="M 148 237 L 184 237" fill="none" stroke="var(--crew-sora-ink)" stroke-width="2" />
							<path d="M 148 301 L 184 301" fill="none" stroke="var(--crew-dana-ink)" stroke-width="2" />

							<rect x="184" y="18" width="564" height="54" rx="8" fill="var(--nm-accent-bg)" stroke="var(--nm-accent)" />
							<text x="198" y="40" font-size="13" font-weight="600" fill="var(--nm-accent)">Nomi (platform)</text>
							<text x="198" y="58" font-size="12" class="mono" fill="var(--nm-text)">vX.Y.Z* (.patchN / .hotfixN)</text>
							<text x="466" y="40" font-size="12" class="mono" font-weight="600" fill="var(--nm-text)">staging.yml / release.yml</text>
							<text x="466" y="58" font-size="12" fill="var(--nm-text-2)">backend, frontend-new, gallery, refs</text>

							<rect x="184" y="82" width="564" height="54" rx="8" fill="var(--crew-tara-bg)" stroke="var(--crew-tara-ink)" />
							<text x="198" y="104" font-size="13" font-weight="600" fill="var(--crew-tara-ink)">Desk (desk)</text>
							<text x="198" y="122" font-size="12" class="mono" fill="var(--nm-text)">desk-vX.Y.Z* (.patchN / .hotfixN)</text>
							<text x="466" y="104" font-size="12" class="mono" font-weight="600" fill="var(--nm-text)">desk-release.yml</text>
							<text x="466" y="122" font-size="12" fill="var(--nm-text-2)">Desk deploy only · never Latest</text>

							<rect x="184" y="146" width="564" height="54" rx="8" fill="var(--crew-iris-bg)" stroke="var(--crew-iris-ink)" />
							<text x="198" y="168" font-size="13" font-weight="600" fill="var(--crew-iris-ink)">Native app (native)</text>
							<text x="198" y="186" font-size="12" class="mono" fill="var(--nm-text)">native-vX.Y.Z* [-debug]</text>
							<text x="466" y="168" font-size="12" class="mono" font-weight="600" fill="var(--nm-text)">native-release.yml</text>
							<text x="466" y="186" font-size="12" fill="var(--nm-text-2)">Release or Debug builds · never Latest</text>

							<rect x="184" y="210" width="564" height="54" rx="8" fill="var(--crew-sora-bg)" stroke="var(--crew-sora-ink)" />
							<text x="198" y="232" font-size="13" font-weight="600" fill="var(--crew-sora-ink)">Refs (refs)</text>
							<text x="198" y="250" font-size="12" class="mono" fill="var(--nm-text)">refs-vX.Y.Z* (.patchN / .hotfixN)</text>
							<text x="466" y="232" font-size="12" class="mono" font-weight="600" fill="var(--nm-text)">refs-release.yml</text>
							<text x="466" y="250" font-size="12" fill="var(--nm-text-2)">Production only · never Latest</text>

							<rect x="184" y="274" width="564" height="54" rx="8" fill="var(--crew-dana-bg)" stroke="var(--crew-dana-ink)" />
							<text x="198" y="296" font-size="13" font-weight="600" fill="var(--crew-dana-ink)">Gallery (gallery)</text>
							<text x="198" y="314" font-size="12" class="mono" fill="var(--nm-text)">gallery-vX.Y.Z* (.patchN / .hotfixN)</text>
							<text x="466" y="296" font-size="12" class="mono" font-weight="600" fill="var(--nm-text)">gallery-release.yml</text>
							<text x="466" y="314" font-size="12" fill="var(--nm-text-2)">Gallery deploy only · never Latest</text>
						</svg>
					</div>
				</section>

				<section>
					{@render heading('03 · Desk workflow', 'Creating a release')}
					<ol class="grid grid-cols-1 gap-2.5 sm:grid-cols-2 lg:grid-cols-4">
						{#each STEPS as step, i (step.title)}
							<li class={CARD}>
								<Pill tone={i === STEPS.length - 1 ? 'go' : i === 2 ? 'warn' : 'muted'} label={`Step ${i + 1}`} />
								<p class="mt-2 text-ui font-semibold text-text">{step.title}</p>
								<p class="mt-1 text-caption leading-normal text-text-2">{step.body}</p>
							</li>
						{/each}
					</ol>
				</section>

				<section>
					{@render heading('04 · Reference and governance', 'Tags, approvals, and team rules')}
					<div class="overflow-x-auto rounded-md border border-border bg-surface">
						<table class="w-full min-w-[660px] border-collapse text-left text-caption">
							<thead>
								<tr class="border-b border-border bg-surface-2 font-mono tracking-label text-text-3 uppercase">
									<th class="px-3.5 py-2.5 font-medium">App</th>
									<th class="px-3.5 py-2.5 font-medium">Staging tag</th>
									<th class="px-3.5 py-2.5 font-medium">Production and follow-up</th>
									<th class="px-3.5 py-2.5 font-medium">Workflow</th>
									<th class="px-3.5 py-2.5 font-medium">Next staging and Latest</th>
								</tr>
							</thead>
							<tbody>
								{#each TRACKS as t (t.app)}
									<tr class="border-b border-border align-top last:border-b-0">
										<td class="px-3.5 py-2.5"><span class={[TAG, t.tone]}><span aria-hidden="true" class="size-1.25 rounded-full bg-current"></span>{t.app}</span></td>
										<td class="px-3.5 py-2.5 font-mono text-text">{t.staging}</td>
										<td class="px-3.5 py-2.5 font-mono text-text">{t.production}</td>
										<td class="px-3.5 py-2.5 font-mono text-text">{t.workflow}</td>
										<td class="px-3.5 py-2.5 text-text-2">{t.extra}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>

					<div class="mt-2.5 grid grid-cols-1 gap-2.5 md:grid-cols-2">
						<div class={CARD}>
							<p class="text-ui font-semibold text-text">Approval rules</p>
							<ul class="mt-2 flex list-disc flex-col gap-1.5 pl-4 text-caption leading-normal text-text-2">
								<li><span class="font-medium text-text">Staging:</span> no approvals, publish right away.</li>
								<li><span class="font-medium text-text">Production (every app):</span> 2 approvals on the exact commit, the founder or CTO plus a co-founder, or any 2 others when the founder created it.</li>
								<li><span class="font-medium text-text">Branch moved:</span> using the latest commit clears approvals.</li>
								<li><span class="font-medium text-text">Founder or CTO:</span> can publish production without approvals (<span class="font-mono">DESK_FOUNDER_EMAIL</span>, <span class="font-mono">DESK_CTO_EMAIL</span>).</li>
							</ul>
						</div>
						<div class={CARD}>
							<p class="text-ui font-semibold text-text">Engineering ground rules</p>
							<ul class="mt-2 flex list-disc flex-col gap-1.5 pl-4 text-caption leading-normal text-text-2">
								<li>Branch from and open PRs into the newest staging branch: <span class="font-mono">.github/scripts/pr-base.sh</span>.</li>
								<li>Never push to <span class="font-mono">staging/**</span> or <span class="font-mono">release/**</span> directly.</li>
								<li>Never create release tags by hand; release from Desk.</li>
								<li>Conventional Commits with no AI attribution.</li>
							</ul>
						</div>
					</div>
				</section>
			</div>
		</div>
	</dialog>
{/if}

<style>
	svg text {
		font-family: var(--nm-sans);
	}
	svg .mono {
		font-family: var(--nm-mono);
	}
</style>
