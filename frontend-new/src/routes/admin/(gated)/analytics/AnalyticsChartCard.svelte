<script lang="ts">
	import Card from '$lib/ui/primitives/Card.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';

	export type Series = {
		name: string;
		values: number[];
	};

	type Props = {
		title: string;
		chart: 'line' | 'bar' | 'donut';
		labels: string[];
		series: Series[];
		locale?: string;
		chartLabel?: string;
		tableLabel?: string;
		modeAriaLabel?: string;
	};

	let {
		title,
		chart,
		labels,
		series,
		locale = 'en-US',
		chartLabel = 'Chart',
		tableLabel = 'Table',
		modeAriaLabel = 'Display mode',
	}: Props = $props();

	let view = $state<'chart' | 'table'>('chart');
	let activeIndex = $state<number | null>(null);

	const TONES = ['var(--nv-accent)', 'var(--nv-info)', 'var(--nv-warn)', 'var(--nv-violet)', 'var(--nv-danger)'];

	function formatValue(val: number): string {
		if (!Number.isFinite(val)) return '0';
		return new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(val);
	}

	function formatCompact(val: number): string {
		if (!Number.isFinite(val)) return '0';
		return new Intl.NumberFormat(locale, { notation: 'compact', maximumFractionDigits: 1 }).format(val);
	}

	const niceMax = $derived.by(() => {
		const flat = series.flatMap((s) => s.values).filter((n) => Number.isFinite(n));
		const rawMax = flat.length ? Math.max(...flat, 0) : 1;
		if (rawMax <= 0) return 1;
		const exp = Math.floor(Math.log10(rawMax));
		const base = 10 ** exp;
		const scaled = rawMax / base;
		const step = scaled <= 1.2 ? 1.2 : scaled <= 2 ? 2 : scaled <= 2.5 ? 2.5 : scaled <= 5 ? 5 : 10;
		return step * base;
	});

	const yTicks = $derived([niceMax, niceMax * 0.5, 0]);

	const lineData = $derived.by(() => {
		const width = 460;
		const height = 168;
		const padStart = 38;
		const padEnd = 12;
		const padTop = 14;
		const padBottom = 10;
		const innerW = width - padStart - padEnd;
		const innerH = height - padTop - padBottom;
		const count = Math.max(labels.length, 1);
		const xPositions = labels.map((_, idx) =>
			count === 1 ? padStart + innerW / 2 : padStart + (idx / (count - 1)) * innerW,
		);
		const paths = series.map((s, sIdx) => {
			const pts = labels.map((_, idx) => {
				const val = Math.max(0, s.values[idx] ?? 0);
				const x = xPositions[idx];
				const y = padTop + innerH - (val / niceMax) * innerH;
				return { x, y, val };
			});
			const d = pts.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x.toFixed(1)} ${p.y.toFixed(1)}`).join(' ');
			return { name: s.name, color: TONES[sIdx % TONES.length], pts, d };
		});
		return { width, height, padStart, padEnd, padTop, innerH, xPositions, paths };
	});

	const donutTotal = $derived.by(() =>
		(series[0]?.values ?? []).reduce((acc, n) => acc + Math.max(0, n), 0),
	);

	const donutSlices = $derived.by(() => {
		const values = series[0]?.values ?? [];
		const total = donutTotal || 1;
		const radius = 52;
		const circumference = 2 * Math.PI * radius;
		let offset = 0;
		return labels.map((label, idx) => {
			const val = Math.max(0, values[idx] ?? 0);
			const frac = val / total;
			const gap = labels.length > 1 ? 2.5 : 0;
			const dash = Math.max(0, frac * circumference - gap);
			const slice = {
				label,
				value: val,
				pct: Math.round(frac * 100),
				color: TONES[idx % TONES.length],
				dashArray: `${dash} ${circumference}`,
				dashOffset: -offset,
			};
			offset += frac * circumference;
			return slice;
		});
	});

	const summaryText = $derived.by(() => {
		if (activeIndex !== null && labels[activeIndex]) {
			const parts = series.map((s) => `${s.name}: ${formatValue(s.values[activeIndex!] ?? 0)}`);
			return `${labels[activeIndex]} · ${parts.join(' · ')}`;
		}
		if (chart === 'donut') {
			return `${formatValue(donutTotal)} total`;
		}
		return series
			.map((s) => `${s.name}: ${formatValue(s.values.reduce((acc, n) => acc + Math.max(0, n), 0))}`)
			.join(' · ');
	});

	const xLabelStep = $derived(labels.length > 12 ? Math.ceil(labels.length / 7) : labels.length > 7 ? 2 : 1);
</script>

<Card padding="md">
	<div class="ac-wrap">
		<header class="ac-head">
			<div class="ac-copy">
				<h2 class="ac-title">{title}</h2>
				<p class="ac-summary">{summaryText}</p>
			</div>
			<Segmented
				ariaLabel={modeAriaLabel}
				size="sm"
				options={[
					{ value: 'chart', label: chartLabel },
					{ value: 'table', label: tableLabel },
				]}
				value={view}
				onchange={(next) => (view = next as 'chart' | 'table')}
			/>
		</header>

		{#if view === 'table'}
			<div class="ac-scroll" data-nv-scroll role="region" aria-label={title}>
				<table class="ac-table">
					<thead>
						<tr>
							<th scope="col">{title}</th>
							{#each series as s (s.name)}
								<th scope="col" class="ac-num">{s.name}</th>
							{/each}
						</tr>
					</thead>
					<tbody>
						{#each labels as label, idx (idx)}
							<tr>
								<td>{label}</td>
								{#each series as s (s.name)}
									<td class="ac-num">{formatValue(s.values[idx] ?? 0)}</td>
								{/each}
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{:else if chart === 'line'}
			<div class="ac-legend">
				{#each series as s, idx (s.name)}
					<span class="ac-leg-item">
						<span class="ac-dot" style={`background:${TONES[idx % TONES.length]}`} aria-hidden="true"></span>
						<span>{s.name}</span>
					</span>
				{/each}
			</div>
			<svg
				class="ac-svg"
				viewBox={`0 0 ${lineData.width} ${lineData.height}`}
				role="img"
				aria-label={`${title}: ${summaryText}`}
				onmouseleave={() => (activeIndex = null)}
			>
				{#each yTicks as tick, idx (idx)}
					{@const y = lineData.padTop + (idx / 2) * lineData.innerH}
					<line x1={lineData.padStart} y1={y} x2={lineData.width - lineData.padEnd} y2={y} class="ac-grid" />
					<text x={lineData.padStart - 8} y={y + 4} text-anchor="end" class="ac-axis-text">
						{formatCompact(tick)}
					</text>
				{/each}

				{#each lineData.paths as p (p.name)}
					<path d={p.d} fill="none" stroke={p.color} stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
					{#each p.pts as pt, idx (idx)}
						{#if activeIndex === idx}
							<circle cx={pt.x} cy={pt.y} r="4" fill={p.color} />
						{/if}
					{/each}
				{/each}

				{#each lineData.xPositions as x, idx (idx)}
					{@const bandW = lineData.xPositions.length > 1 ? (lineData.width - lineData.padStart - lineData.padEnd) / lineData.xPositions.length : 48}
					<rect
						x={x - bandW / 2}
						y={lineData.padTop}
						width={bandW}
						height={lineData.innerH}
						fill="transparent"
						role="button"
						tabindex="0"
						aria-label={`${labels[idx]}: ${series.map((s) => `${s.name} ${formatValue(s.values[idx] ?? 0)}`).join(', ')}`}
						onmouseenter={() => (activeIndex = idx)}
						onfocus={() => (activeIndex = idx)}
						onclick={() => (activeIndex = activeIndex === idx ? null : idx)}
						onkeydown={(e) => {
							if (e.key === 'Enter' || e.key === ' ') {
								e.preventDefault();
								activeIndex = idx;
							}
						}}
					/>
				{/each}
			</svg>
			<div class="ac-xlabels" aria-hidden="true">
				{#each labels as label, idx (idx)}
					<span class="ac-xlabel" data-show={idx % xLabelStep === 0 || idx === labels.length - 1}>
						{idx % xLabelStep === 0 || idx === labels.length - 1 ? label : ''}
					</span>
				{/each}
			</div>
		{:else if chart === 'donut'}
			<div class="ac-donut-wrap">
				<svg class="ac-donut-svg" viewBox="0 0 140 140" role="img" aria-label={`${title}: ${summaryText}`}>
					<g transform="rotate(-90 70 70)">
						{#each donutSlices as slice, idx (slice.label)}
							<circle
								cx="70"
								cy="70"
								r="52"
								fill="none"
								stroke={slice.color}
								stroke-width={activeIndex === idx ? 18 : 14}
								stroke-dasharray={slice.dashArray}
								stroke-dashoffset={slice.dashOffset}
								role="button"
								tabindex="0"
								aria-label={`${slice.label}: ${formatValue(slice.value)} (${slice.pct}%)`}
								onmouseenter={() => (activeIndex = idx)}
								onmouseleave={() => (activeIndex = null)}
								onfocus={() => (activeIndex = idx)}
								onblur={() => (activeIndex = null)}
								onclick={() => (activeIndex = activeIndex === idx ? null : idx)}
								onkeydown={(e) => {
									if (e.key === 'Enter' || e.key === ' ') {
										e.preventDefault();
										activeIndex = activeIndex === idx ? null : idx;
									}
								}}
							/>
						{/each}
					</g>
					<text x="70" y="68" text-anchor="middle" class="ac-donut-num">
						{activeIndex !== null && donutSlices[activeIndex]
							? `${donutSlices[activeIndex].pct}%`
							: formatCompact(donutTotal)}
					</text>
					<text x="70" y="84" text-anchor="middle" class="ac-donut-sub">
						{activeIndex !== null && donutSlices[activeIndex] ? donutSlices[activeIndex].label : 'Total'}
					</text>
				</svg>
				<ul class="ac-donut-list">
					{#each donutSlices as slice, idx (slice.label)}
						<li>
							<button
								type="button"
								class="ac-donut-row"
								data-active={activeIndex === idx}
								onmouseenter={() => (activeIndex = idx)}
								onmouseleave={() => (activeIndex = null)}
								onclick={() => (activeIndex = activeIndex === idx ? null : idx)}
							>
								<span class="ac-leg-item">
									<span class="ac-dot" style={`background:${slice.color}`} aria-hidden="true"></span>
									<span>{slice.label}</span>
								</span>
								<span class="ac-donut-vals">
									<span>{formatValue(slice.value)}</span>
									<strong>{slice.pct}%</strong>
								</span>
							</button>
						</li>
					{/each}
				</ul>
			</div>
		{:else}
			<ul class="ac-bars">
				{#each labels as label, idx (label)}
					{@const val = Math.max(0, series[0]?.values[idx] ?? 0)}
					{@const ratio = niceMax > 0 ? Math.min(1, val / niceMax) : 0}
					<li class="ac-bar-row">
						<div class="ac-bar-top">
							<span class="ac-bar-label">{label}</span>
							<strong class="ac-bar-val">{formatValue(val)}</strong>
						</div>
						<div class="ac-bar-track" aria-hidden="true">
							<span class="ac-bar-fill" style={`transform: scaleX(${ratio}); background: ${TONES[idx % TONES.length]}`}></span>
						</div>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
</Card>

<style>
	.ac-wrap {
		display: flex;
		flex-direction: column;
		gap: 14px;
		min-width: 0;
	}

	.ac-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.ac-copy {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.ac-title {
		margin: 0;
		font-size: 15px;
		line-height: 1.3;
		font-weight: 600;
		letter-spacing: -0.01em;
		color: var(--nv-text);
	}

	.ac-summary {
		margin: 0;
		font-size: 12px;
		line-height: 1.4;
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}

	.ac-legend {
		display: flex;
		flex-wrap: wrap;
		gap: 12px;
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.ac-leg-item {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}

	.ac-dot {
		width: 8px;
		height: 8px;
		border-radius: var(--nv-r-pill);
		flex-shrink: 0;
	}

	.ac-svg {
		width: 100%;
		height: auto;
		display: block;
		overflow: visible;
	}

	.ac-grid {
		stroke: var(--nv-border);
		stroke-width: 1;
	}

	.ac-axis-text {
		fill: var(--nv-text-2);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
	}

	.ac-xlabels {
		display: flex;
		justify-content: space-between;
		padding-left: 38px;
		padding-right: 12px;
		font-size: 12px;
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}

	.ac-xlabel[data-show='false'] {
		display: none;
	}

	.ac-donut-wrap {
		display: grid;
		grid-template-columns: 140px minmax(0, 1fr);
		gap: 16px;
		align-items: center;
	}

	.ac-donut-svg {
		width: 140px;
		height: 140px;
		display: block;
	}

	.ac-donut-num {
		fill: var(--nv-text);
		font-size: 18px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.ac-donut-sub {
		fill: var(--nv-text-3);
		font-size: 11px;
	}

	.ac-donut-list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.ac-donut-row {
		width: 100%;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 6px 8px;
		border-radius: var(--nv-r-sm);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
		cursor: pointer;
		transition: background-color var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.ac-donut-row[data-active='true'] {
		background: var(--nv-rail);
		border-color: var(--nv-border);
	}

	.ac-donut-vals {
		display: inline-flex;
		align-items: baseline;
		gap: 8px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
		font-size: 12px;
	}

	.ac-donut-vals strong {
		color: var(--nv-text);
		font-size: 13px;
	}

	.ac-bars {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.ac-bar-row {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.ac-bar-top {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 8px;
		font-size: 13px;
	}

	.ac-bar-label {
		color: var(--nv-text);
		font-weight: 500;
	}

	.ac-bar-val {
		color: var(--nv-text);
		font-variant-numeric: tabular-nums;
	}

	.ac-bar-track {
		height: 7px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		overflow: hidden;
	}

	.ac-bar-fill {
		display: block;
		width: 100%;
		height: 100%;
		border-radius: var(--nv-r-pill);
		transform-origin: left center;
		transition: transform var(--nv-dur-menu) var(--nv-ease-out);
	}

	.ac-scroll {
		overflow-x: auto;
		-webkit-overflow-scrolling: touch;
		touch-action: pan-x pan-y;
	}

	.ac-table {
		width: 100%;
		border-collapse: collapse;
		font-size: 13px;
	}

	.ac-table th,
	.ac-table td {
		padding: 8px 10px;
		border-bottom: 1px solid var(--nv-border);
		text-align: left;
		white-space: nowrap;
	}

	.ac-table th {
		color: var(--nv-text-2);
		font-weight: 500;
		background: var(--nv-rail);
	}

	.ac-table tbody tr:last-child td {
		border-bottom: none;
	}

	.ac-num {
		text-align: right;
		font-variant-numeric: tabular-nums;
	}

	@container (max-width: 440px) {
		.ac-donut-wrap {
			grid-template-columns: minmax(0, 1fr);
			justify-items: center;
		}

		.ac-donut-list {
			width: 100%;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.ac-bar-fill {
			transition: none;
		}
	}
</style>
