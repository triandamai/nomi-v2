<script lang="ts">
	import { ArrowUpRight, Check, CheckSquare, Sparkles, Square } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '../primitives/Badge.svelte';
	import Button from '../primitives/Button.svelte';

	export type DataTone = 'neutral' | 'positive' | 'negative' | 'warning';

	export type DataListItem = {
		title: string;
		detail?: string;
		meta?: string;
		done?: boolean;
		href?: string;
	};

	export type DataField = {
		label: string;
		value: string;
	};

	export type DataAction = {
		label: string;
		message: string;
		variant?: 'primary' | 'secondary';
	};

	export type ComparisonRow = {
		label: string;
		values: string[];
	};

	type Props = {
		kind: 'table' | 'comparison' | 'list' | 'answer' | 'card';
		title?: string;
		source?: string;
		columns?: string[];
		rows?: string[][];
		options?: string[];
		comparisonRows?: ComparisonRow[];
		recommended?: number;
		verdict?: string;
		recommendedLabel?: string;
		listStyle?: 'bullet' | 'numbered' | 'check';
		items?: DataListItem[];
		eyebrow?: string;
		subtitle?: string;
		label?: string;
		value?: string;
		detail?: string;
		highlight?: DataField;
		fields?: DataField[];
		body?: string;
		link?: { label: string; href: string };
		actions?: DataAction[];
		tone?: DataTone;
		onAction?: (message: string) => void;
		class?: string;
	};

	let {
		kind,
		title = '',
		source,
		columns = [],
		rows = [],
		options = [],
		comparisonRows = [],
		recommended,
		verdict,
		recommendedLabel = 'Recommended',
		listStyle = 'bullet',
		items = [],
		eyebrow,
		subtitle,
		label,
		value = '',
		detail,
		highlight,
		fields = [],
		body,
		link,
		actions = [],
		tone = 'neutral',
		onAction,
		class: className = '',
	}: Props = $props();

	const badgeTone = $derived<'neutral' | 'accent' | 'warn' | 'danger'>(
		tone === 'positive' ? 'accent' : tone === 'warning' ? 'warn' : tone === 'negative' ? 'danger' : 'neutral',
	);

	function actionVariant(action: DataAction, idx: number): 'primary' | 'secondary' {
		if (action.variant) return action.variant;
		return idx === actions.length - 1 ? 'primary' : 'secondary';
	}

	const hasPrimaryAction = $derived(actions.some((action, idx) => actionVariant(action, idx) === 'primary'));
	const footControlCount = $derived((link ? 1 : 0) + actions.length);

	function isExternal(href: string): boolean {
		return href.startsWith('http://') || href.startsWith('https://');
	}
</script>

<section class={`dv-card ${className}`.trim()} data-kind={kind} data-tone={tone} aria-label={title || label || kind}>
	{#if kind === 'table'}
		{#if title}
			<header class="dv-head">
				<h3 class="dv-title">{title}</h3>
				{#if source}
					<span class="dv-source">{source}</span>
				{/if}
			</header>
		{/if}
		<div class="dv-scroll" data-nv-scroll role="region" aria-label={title || 'Data table'}>
			<table class="dv-table">
				<thead>
					<tr>
						{#each columns as col, cIdx (cIdx)}
							<th scope="col">{col}</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each rows as row, rIdx (rIdx)}
						<tr>
							{#each row as cell, cellIdx (cellIdx)}
								<td>{cell}</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		{#if source && !title}
			<footer class="dv-foot">{source}</footer>
		{/if}
	{:else if kind === 'comparison'}
		{#if title}
			<header class="dv-head">
				<h3 class="dv-title">{title}</h3>
			</header>
		{/if}
		<div class="dv-scroll dv-compare-wrap" data-nv-scroll role="region" aria-label={title || 'Comparison'}>
			<table class="dv-table dv-compare">
				<thead>
					<tr>
						<th scope="col" class="dv-corner"></th>
						{#each options as opt, optIdx (optIdx)}
							<th scope="col" data-rec={recommended === optIdx ? 'true' : undefined}>
								<div class="dv-opt-head">
									<span>{opt}</span>
									{#if recommended === optIdx}
										<Badge tone="accent">{recommendedLabel}</Badge>
									{/if}
								</div>
							</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each comparisonRows as row, rIdx (rIdx)}
						<tr>
							<th scope="row" class="dv-row-label">{row.label}</th>
							{#each row.values as val, vIdx (vIdx)}
								<td data-rec={recommended === vIdx ? 'true' : undefined}>{val}</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<div class="dv-compare-cards" role="list" aria-label={title || 'Comparison'}>
			{#each options as opt, optIdx (optIdx)}
				<article class="dv-opt-card" data-rec={recommended === optIdx ? 'true' : undefined} role="listitem">
					<div class="dv-opt-card-head">
						<span class="dv-opt-card-name">{opt}</span>
						{#if recommended === optIdx}
							<Badge tone="accent">{recommendedLabel}</Badge>
						{/if}
					</div>
					<dl class="dv-opt-dl">
						{#each comparisonRows as row, rIdx (rIdx)}
							<div class="dv-opt-row">
								<dt>{row.label}</dt>
								<dd>{row.values[optIdx] ?? '—'}</dd>
							</div>
						{/each}
					</dl>
				</article>
			{/each}
		</div>
		{#if verdict}
			<footer class="dv-verdict">
				<span class="dv-verdict-icon" aria-hidden="true">
					<Icon icon={Sparkles} size={13} />
				</span>
				<p>{verdict}</p>
			</footer>
		{/if}
	{:else if kind === 'list'}
		{#if title}
			<header class="dv-head">
				<h3 class="dv-title">{title}</h3>
			</header>
		{/if}
		<ol class="dv-list" data-style={listStyle}>
			{#each items as item, idx (idx)}
				<li class="dv-list-item" data-done={item.done ? 'true' : undefined}>
					<span class="dv-marker" aria-hidden="true">
						{#if listStyle === 'check'}
							<Icon icon={item.done ? CheckSquare : Square} size={15} />
						{:else if listStyle === 'numbered'}
							<span class="dv-num">{idx + 1}</span>
						{:else}
							<span class="dv-dot"></span>
						{/if}
					</span>
					<div class="dv-item-copy">
						{#if item.href}
							<a
								href={item.href}
								target={isExternal(item.href) ? '_blank' : undefined}
								rel={isExternal(item.href) ? 'noopener noreferrer' : undefined}
								class="dv-item-link"
							>
								<span>{item.title}</span>
								<Icon icon={ArrowUpRight} size={13} />
							</a>
						{:else}
							<span class="dv-item-title">{item.title}</span>
						{/if}
						{#if item.detail}
							<span class="dv-item-detail">{item.detail}</span>
						{/if}
					</div>
					{#if item.meta}
						<span class="dv-item-meta">{item.meta}</span>
					{/if}
				</li>
			{/each}
		</ol>
	{:else if kind === 'answer'}
		<div class="dv-answer">
			{#if label}
				<span class="dv-answer-label">{label}</span>
			{/if}
			<div class="dv-answer-row">
				<strong class="dv-answer-value">{value}</strong>
				{#if tone !== 'neutral'}
					<Badge tone={badgeTone}>
						{#if tone === 'positive'}
							<Icon icon={Check} size={12} />
						{/if}
						<span>{tone === 'positive' ? 'Good' : tone === 'warning' ? 'Heads up' : 'Needs attention'}</span>
					</Badge>
				{/if}
			</div>
			{#if detail}
				<p class="dv-answer-detail">{detail}</p>
			{/if}
		</div>
	{:else}
		<div class="dv-fact">
			<div class="dv-fact-top" data-has-hl={highlight ? 'true' : undefined}>
				<div class="dv-fact-titles">
					<div class="dv-fact-title-row">
						<h3 class="dv-fact-title">{title}</h3>
						{#if eyebrow}
							{#if tone !== 'neutral'}
								<Badge tone={badgeTone}>
									{#if tone === 'positive'}
										<Icon icon={Check} size={12} />
									{/if}
									<span>{eyebrow}</span>
								</Badge>
							{:else}
								<span class="dv-eyebrow">{eyebrow}</span>
							{/if}
						{/if}
					</div>
					{#if subtitle}
						<p class="dv-fact-sub">{subtitle}</p>
					{/if}
				</div>
				{#if highlight}
					<div class="dv-highlight">
						<span class="dv-hl-label">{highlight.label}</span>
						<strong class="dv-hl-val">{highlight.value}</strong>
					</div>
				{/if}
			</div>

			{#if fields.length > 0}
				<dl class="dv-fields">
					{#each fields as field, idx (idx)}
						<div class="dv-field">
							<dt>{field.label}</dt>
							<dd>{field.value}</dd>
						</div>
					{/each}
				</dl>
			{/if}

			{#if body}
				<p class="dv-body">{body}</p>
			{/if}
		</div>
		{#if link || actions.length > 0}
			<footer class="dv-card-foot" data-count={footControlCount}>
				{#if link && !hasPrimaryAction}
					{#if actions.length > 0}
						<div class="dv-foot-leading">
							{#each actions as action, idx (idx)}
								<Button
									size="sm"
									variant="secondary"
									onclick={() => onAction?.(action.message)}
								>
									{action.label}
								</Button>
							{/each}
						</div>
					{/if}
					<div class="dv-actions">
						<Button
							size="sm"
							variant="primary"
							href={link.href}
							target={isExternal(link.href) ? '_blank' : '_self'}
						>
							<span>{link.label}</span>
							<Icon icon={ArrowUpRight} size={14} />
						</Button>
					</div>
				{:else}
					{#if link}
						<div class="dv-foot-leading">
							<Button
								size="sm"
								variant="secondary"
								href={link.href}
								target={isExternal(link.href) ? '_blank' : '_self'}
							>
								<span>{link.label}</span>
								<Icon icon={ArrowUpRight} size={14} />
							</Button>
						</div>
					{/if}
					{#if actions.length > 0}
						<div class="dv-actions">
							{#each actions as action, idx (idx)}
								<Button
									size="sm"
									variant={actionVariant(action, idx)}
									onclick={() => onAction?.(action.message)}
								>
									{action.label}
								</Button>
							{/each}
						</div>
					{/if}
				{/if}
			</footer>
		{/if}
	{/if}
</section>

<style>
	.dv-card {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.dv-card[data-tone='positive'] {
		border-color: color-mix(in oklab, var(--nv-accent) 32%, var(--nv-border));
	}

	.dv-card[data-tone='warning'] {
		border-color: color-mix(in oklab, var(--nv-warn) 36%, var(--nv-border));
	}

	.dv-card[data-tone='negative'] {
		border-color: color-mix(in oklab, var(--nv-danger) 36%, var(--nv-border));
	}

	.dv-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 11px 14px;
		border-bottom: 1px solid var(--nv-border);
	}

	.dv-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.dv-source,
	.dv-foot {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.dv-foot {
		padding: 8px 14px;
		border-top: 1px solid var(--nv-border);
	}

	.dv-scroll {
		width: 100%;
		max-width: 100%;
		overflow-x: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
	}

	.dv-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--nv-text-body);
		font-variant-numeric: tabular-nums;
	}

	.dv-table th,
	.dv-table td {
		padding: 10px 14px;
		text-align: start;
		border-bottom: 1px solid var(--nv-border);
		white-space: nowrap;
	}

	.dv-table thead th {
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-3);
		background: var(--nv-rail);
	}

	.dv-table tbody tr:last-child th,
	.dv-table tbody tr:last-child td {
		border-bottom: 0;
	}

	.dv-corner {
		position: sticky;
		inset-inline-start: 0;
		z-index: 2;
		background: var(--nv-rail);
		border-inline-end: 1px solid var(--nv-border);
	}

	.dv-row-label {
		position: sticky;
		inset-inline-start: 0;
		z-index: 1;
		font-weight: 500;
		color: var(--nv-text-2);
		background: var(--nv-surface);
		border-inline-end: 1px solid var(--nv-border);
	}

	.dv-compare-wrap {
		display: block;
	}

	.dv-compare-cards {
		display: none;
		flex-direction: column;
		gap: 10px;
		padding: 12px;
	}

	.dv-opt-card {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.dv-opt-card[data-rec='true'] {
		border-color: color-mix(in oklab, var(--nv-accent) 34%, var(--nv-border));
	}

	.dv-opt-card-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 10px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.dv-opt-card[data-rec='true'] .dv-opt-card-head {
		background: color-mix(in oklab, var(--nv-accent-soft) 50%, var(--nv-surface));
	}

	.dv-opt-card-name {
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.dv-opt-dl {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 2px 12px;
	}

	.dv-opt-row {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
		padding: 8px 0;
		border-bottom: 1px solid var(--nv-border);
	}

	.dv-opt-row:last-child {
		border-bottom: 0;
	}

	.dv-opt-row dt {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.dv-opt-row dd {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
		text-align: end;
	}

	.dv-opt-head {
		display: flex;
		align-items: center;
		gap: 6px;
		color: var(--nv-text);
	}

	.dv-compare th[data-rec='true'],
	.dv-compare td[data-rec='true'] {
		background: color-mix(in oklab, var(--nv-accent-soft) 55%, var(--nv-surface));
		color: var(--nv-text);
	}

	.dv-verdict {
		display: flex;
		align-items: flex-start;
		gap: 8px;
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
		font-size: var(--nv-text-meta);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.dv-verdict p {
		margin: 0;
	}

	.dv-verdict-icon {
		display: inline-flex;
		margin-top: 2px;
		flex-shrink: 0;
		color: var(--nv-accent-text);
	}

	.dv-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 4px 0;
		list-style: none;
	}

	.dv-list-item {
		display: flex;
		align-items: flex-start;
		gap: 10px;
		padding: 9px 14px;
		border-bottom: 1px solid var(--nv-border);
	}

	.dv-list-item:last-child {
		border-bottom: 0;
	}

	.dv-marker {
		display: inline-flex;
		width: 18px;
		height: 20px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		color: var(--nv-text-3);
	}

	.dv-list-item[data-done='true'] .dv-marker {
		color: var(--nv-accent-text);
	}

	.dv-dot {
		width: 5px;
		height: 5px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-text-3);
	}

	.dv-num {
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.dv-item-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.dv-item-title,
	.dv-item-link {
		font-size: var(--nv-text-body);
		font-weight: 500;
		line-height: 1.4;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.dv-list-item[data-done='true'] .dv-item-title {
		color: var(--nv-text-3);
		text-decoration: line-through;
	}

	.dv-item-link {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		text-decoration: none;
	}

	@media (hover: hover) {
		.dv-item-link:hover {
			color: var(--nv-accent-text);
		}
	}

	.dv-item-detail {
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.dv-item-meta {
		flex-shrink: 0;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.dv-answer {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 16px;
	}

	.dv-answer-label {
		font-size: var(--nv-text-meta);
		font-weight: 500;
		color: var(--nv-text-3);
	}

	.dv-answer-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
	}

	.dv-answer-value {
		font-size: 28px;
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.1;
		letter-spacing: -0.025em;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.dv-card[data-tone='positive'] .dv-answer-value {
		color: var(--nv-accent-text);
	}

	.dv-card[data-tone='warning'] .dv-answer-value {
		color: var(--nv-warn);
	}

	.dv-card[data-tone='negative'] .dv-answer-value {
		color: var(--nv-danger);
	}

	.dv-answer-detail {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.dv-fact {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 14px 16px;
	}

	.dv-fact-top {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-start;
		justify-content: space-between;
		gap: 12px;
	}

	.dv-fact-titles {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 3px;
	}

	.dv-fact-title-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.dv-fact-top:not([data-has-hl='true']) .dv-fact-title-row {
		justify-content: space-between;
	}

	.dv-eyebrow {
		font-size: var(--nv-text-meta);
		font-weight: 500;
		color: var(--nv-text-3);
	}

	.dv-fact-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.dv-fact-sub {
		margin: 0;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.dv-highlight {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 2px;
	}

	.dv-hl-label {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.dv-hl-val {
		font-size: var(--nv-text-kpi);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.15;
		letter-spacing: -0.02em;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.dv-fields {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
		gap: 10px 14px;
		margin: 0;
		padding-top: 10px;
		border-top: 1px solid var(--nv-border);
	}

	.dv-field {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.dv-field dt {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.dv-field dd {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.dv-body {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.55;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.dv-card-foot {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding: 10px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.dv-foot-leading {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.dv-actions {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
	}

	@container (max-width: 440px) {
		.dv-compare-wrap {
			display: none;
		}

		.dv-compare-cards {
			display: flex;
		}

		.dv-fact {
			gap: 12px;
			padding: 14px;
		}

		.dv-fact-top {
			flex-direction: column;
			gap: 12px;
		}

		.dv-fact-titles {
			width: 100%;
		}

		.dv-fact-title-row {
			justify-content: space-between;
			width: 100%;
		}

		.dv-highlight {
			width: 100%;
			flex-direction: row;
			align-items: center;
			justify-content: space-between;
			gap: 12px;
			padding: 11px 14px;
			border-radius: var(--nv-r-md);
			border: 1px solid var(--nv-border);
			background: var(--nv-rail);
		}

		.dv-hl-val {
			font-size: 20px;
		}

		.dv-fields {
			display: flex;
			flex-direction: column;
			gap: 0;
			padding-top: 2px;
		}

		.dv-field {
			flex-direction: row;
			align-items: baseline;
			justify-content: space-between;
			gap: 12px;
			padding: 9px 0;
			border-bottom: 1px solid var(--nv-border);
		}

		.dv-field:last-child {
			padding-bottom: 0;
			border-bottom: 0;
		}

		.dv-field dd {
			text-align: end;
		}

		.dv-card-foot {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
			gap: 8px;
			padding: 12px 14px;
		}

		.dv-card-foot[data-count='2'] {
			grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		}

		.dv-foot-leading,
		.dv-actions {
			display: contents;
			margin-inline-start: 0;
		}

		.dv-card-foot :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}
	}
</style>
