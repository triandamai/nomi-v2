<script lang="ts">
	import { DESIGN_LINT, DESIGN_LINT_COMMAND, DESIGN_RULES, DESIGN_SKILLS, DESIGN_TOKENS, SOURCE_OF_TRUTH_ORDER, USER_STORIES, UX_GATES } from '$lib/domain/brain';

	const skillGroups = [
		{ id: 'nomi', label: 'Nomi' },
		{ id: 'craft', label: 'Craft' },
		{ id: 'workflow', label: 'Workflow' },
	] as const;
</script>

<div class="flex flex-col gap-12">
	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Source of truth hierarchy</h2>
			<p class="text-ui text-text-3">Code is the single source of truth — static files are exploration only.</p>
		</div>
		<ol class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
			{#each SOURCE_OF_TRUTH_ORDER as item (item.rank)}
				<li class="flex items-start gap-4 px-4 py-3.5">
					<span class="mt-0.5 font-mono text-label text-text tabular-nums">0{item.rank}</span>
					<div class="min-w-0 flex-1">
						<div class="font-mono text-caption font-medium text-text">{item.source}</div>
						<p class="mt-0.5 text-caption leading-normal text-text-2">{item.role}</p>
					</div>
				</li>
			{/each}
		</ol>
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Code-first Design Engineering loop</h2>
			<p class="text-ui text-text-3">Enforced by uiSystemLint.test.ts, uxFlowLint.test.ts and .claude/hooks/design-guard.sh (docs/design-engineering-guide.md).</p>
		</div>
		<ol class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
			{#each UX_GATES as step, idx (step.gate)}
				<li class="flex flex-wrap items-start gap-4 px-4 py-3.5">
					<span class="mt-0.5 w-14 shrink-0 font-mono text-label text-text tabular-nums">0{idx + 1} · {step.gate}</span>
					<div class="min-w-0 flex-1">
						<div class="flex flex-wrap items-baseline gap-2">
							<span class="text-ui font-medium text-text">{step.owner}</span>
							<code class="font-mono text-label text-text-3">{step.artifact}</code>
						</div>
						<p class="mt-0.5 text-caption leading-normal text-text-2">{step.action}</p>
					</div>
				</li>
			{/each}
		</ol>
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">User stories</h2>
			<p class="text-ui text-text-3">{USER_STORIES.total} stories in <code class="font-mono text-label">{USER_STORIES.index}</code>, one per file. Status follows production.</p>
		</div>
		<ol class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
			{#each USER_STORIES.byStatus as st (st.status)}
				<li class="flex items-start gap-4 px-4 py-3.5">
					<span class="mt-0.5 w-8 shrink-0 text-right font-mono text-label text-text tabular-nums">{st.count}</span>
					<div class="min-w-0 flex-1">
						<div class="font-mono text-caption font-medium text-text">{st.status}</div>
						<p class="mt-0.5 text-caption leading-normal text-text-2">{st.meaning}</p>
					</div>
				</li>
			{/each}
		</ol>
		<div class="flex flex-wrap gap-1.5">
			{#each USER_STORIES.byDomain as d (d.domain)}
				<span class="rounded-xs border border-border bg-surface px-1.5 py-0.5 font-mono text-label text-text-2">{d.domain} · {d.area} · {d.count}</span>
			{/each}
		</div>
		<p class="text-caption leading-normal text-text-3">Add one: <code class="font-mono text-label break-all text-text-2">{USER_STORIES.addCommand}</code> · Migration order: {USER_STORIES.migrationOrder}.</p>
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Lint & guards</h2>
			<p class="text-ui text-text-3">Run before every UI push: <code class="font-mono text-label break-all text-text-2">{DESIGN_LINT_COMMAND}</code></p>
		</div>
		<ol class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
			{#each DESIGN_LINT as l (l.name)}
				<li class="flex flex-col gap-1.5 px-4 py-3.5">
					<div class="flex flex-wrap items-baseline gap-2">
						<span class="font-mono text-caption font-medium text-text">{l.name}</span>
						<code class="font-mono text-label text-text-3">{l.file}</code>
					</div>
					<p class="text-caption leading-normal text-text-3">{l.when}</p>
					<ul class="flex flex-col gap-1 text-caption leading-normal text-text-2">
						{#each l.checks as c (c)}
							<li>· {c}</li>
						{/each}
					</ul>
				</li>
			{/each}
		</ol>
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Bundled skills</h2>
			<p class="text-ui text-text-3">{DESIGN_SKILLS.length} skills load with the repo in <code class="font-mono text-label">.claude/skills/</code> and <code class="font-mono text-label">.agents/skills/</code>. Type the name as a slash command.</p>
		</div>
		<div class="grid gap-6 md:grid-cols-3">
			{#each skillGroups as g (g.id)}
				<div class="flex flex-col gap-2">
					<h3 class="text-body font-medium text-text">{g.label}</h3>
					<ul class="flex flex-col gap-2">
						{#each DESIGN_SKILLS.filter((sk) => sk.group === g.id) as sk (sk.name)}
							<li class="flex flex-col">
								<span class="font-mono text-caption font-medium text-text">/{sk.name}</span>
								<span class="text-caption leading-normal text-text-2">{sk.use}</span>
							</li>
						{/each}
					</ul>
				</div>
			{/each}
		</div>
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Live design tokens</h2>
			<p class="text-ui text-text-3">OKLCH tokens in frontend-new/src/lib/ui/tokens.css (--nv-*) paired with Desk light-dark() tokens (--nm-*).</p>
		</div>
		<div class="grid gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
			{#each DESIGN_TOKENS as tk (tk.token)}
				<div class="flex items-center gap-3 rounded-md border border-border px-3.5 py-3">
					<span
						aria-hidden="true"
						class="size-8 shrink-0 rounded-sm border border-border-strong"
						style:background-color={`var(${tk.cssVar})`}
					></span>
					<div class="min-w-0 flex-1">
						<div class="font-mono text-caption font-medium text-text">{tk.token}</div>
						<div class="font-mono text-label text-text-3">{tk.light} / {tk.dark}</div>
						<div class="truncate text-caption text-text-2">{tk.role}</div>
					</div>
				</div>
			{/each}
		</div>
	</section>

	<section class="grid gap-6 border-t border-border pt-8 md:grid-cols-2">
		<div class="flex flex-col gap-2.5">
			<h3 class="text-body font-medium text-text">Visual & honesty rules</h3>
			<p class="text-ui leading-relaxed text-text-2">{DESIGN_RULES.character}</p>
			<p class="text-caption leading-normal text-text-3">{DESIGN_RULES.typography}</p>
			<div class="flex flex-wrap gap-1.5 pt-1">
				{#each DESIGN_RULES.mandatoryStates as st (st)}
					<span class="rounded-xs border border-border bg-surface px-1.5 py-0.5 font-mono text-label text-text-2">{st}</span>
				{/each}
			</div>
			<ul class="mt-2 flex flex-col gap-1.5 text-caption leading-normal text-text-2">
				{#each DESIGN_RULES.honestyRules as rule (rule)}
					<li>· {rule}</li>
				{/each}
			</ul>
		</div>

		<div class="flex flex-col gap-2.5">
			<h3 class="text-body font-medium text-text">Where a component goes</h3>
			<ul class="flex flex-col gap-1.5 text-caption leading-normal text-text-2">
				{#each DESIGN_RULES.componentRules as rule (rule)}
					<li>· {rule}</li>
				{/each}
			</ul>
			<h3 class="mt-4 text-body font-medium text-text">Hard bans</h3>
			<ul class="flex flex-col gap-2 text-caption leading-relaxed text-text-2">
				{#each DESIGN_RULES.bannedPatterns as item (item)}
					<li class="flex gap-2.5">
						<span aria-hidden="true" class="mt-2 size-1 shrink-0 rounded-full bg-danger"></span>
						<span>{item}</span>
					</li>
				{/each}
			</ul>
		</div>
	</section>
</div>
