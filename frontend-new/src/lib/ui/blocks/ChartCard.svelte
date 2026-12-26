<script lang="ts">
	import Segmented from '../primitives/Segmented.svelte';

	export type ChartSeries = {
		name: string;
		values: number[];
	};

	type Props = {
		title?: string;
		chart: 'bar' | 'line' | 'donut';
		labels: string[];
		series: ChartSeries[];
		format?: 'text' | 'number' | 'money' | 'percent' | 'date' | 'date_time';
		locale?: string;
		chartLabel?: string;
		tableLabel?: string;
		modeAriaLabel?: string;
		totalLabel?: string;
		class?: string;
	};

	let {
		title = '',
		chart = 'bar',
		labels = [],
		series = [],
		format = 'number',
		locale = 'en',
		chartLabel = 'Chart',
		tableLabel = 'Table',
		modeAriaLabel = 'Display mode',
		totalLabel = 'Total',
		class: className = '',
	}: Props = $props();

	let mode = $state<'chart' | 'table'>('chart');
	let activeIndex = $state<number | null>(null);

	const gradId = $props.id();
	const TONES = ['var(--nv-accent)', 'var(--nv-info)', 'var(--nv-warn)', 'var(--nv-violet)', 'var(--nv-danger)'];

	function formatValue(val: number): string {
		if (!Number.isFinite(val)) return '—';
		if (format === 'percent') {
			return `${new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(val)}%`;
		}
		return new Intl.NumberFormat(locale, { maximumFractionDigits: 2 }).format(val);
	}

	function formatCompact(val: number): string {
		if (!Number.isFinite(val)) return '0';
		if (format === 'percent') return `${new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(val)}%`;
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

	const donutTotal = $derived.by(() => {
		const values = series[0]?.values ?? [];
		return values.reduce((acc, n) => acc + Math.max(0, n), 0);
	});

	const donutSlices = $derived.by(() => {
		const values = series[0]?.values ?? [];
		const total = donutTotal || 1;
		const radius = 58;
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
				percent: Math.round(frac * 100),
				color: TONES[idx % TONES.length],
				dashArray: `${dash} ${circumference}`,
				dashOffset: -offset,
			};
			offset += frac * circumference;
			return slice;
		});
	});

	const activeDonut = $derived(activeIndex !== null ? donutSlices[activeIndex] ?? null : null);

	const lineData = $derived.by(() => {
		const width = 460;
		const height = 168;
		const padStart = 42;
		const padEnd = 16;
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
			const first = pts[0];
			const last = pts[pts.length - 1];
			const baseY = (padTop + innerH).toFixed(1);
			const area =
				first && last ? `${d} L ${last.x.toFixed(1)} ${baseY} L ${first.x.toFixed(1)} ${baseY} Z` : '';
			return { name: s.name, color: TONES[sIdx % TONES.length], pts, d, area };
		});
		return { width, height, padStart, padEnd, padTop, innerH, xPositions, paths };
	});

	const grandTotal = $derived.by(() =>
		series.reduce((acc, s) => acc + s.values.reduce((sAcc, v) => sAcc + Math.max(0, v), 0), 0),
	);

	const summaryText = $derived.by(() => {
		if (activeIndex !== null && labels[activeIndex]) {
			const parts = series.map((s) => `${s.name} ${formatValue(s.values[activeIndex!] ?? 0)}`);
			return `${labels[activeIndex]} · ${parts.join(', ')}`;
		}
		if (chart === 'donut') {
			return `${totalLabel} ${formatValue(donutTotal)} across ${labels.length} groups`;
		}
		if (series.length === 1 && series[0].values.length > 0) {
			const latestIdx = labels.length - 1;
			return `Latest (${labels[latestIdx]}): ${formatValue(series[0].values[latestIdx] ?? 0)}`;
		}
		const totals = series.map((s) => `${s.name} ${formatValue(s.values.reduce((a, b) => a + Math.max(0, b), 0))}`);
		return `${formatValue(grandTotal)} total · ${totals.join(', ')}`;
	});
</script>

<section class={`ch-card ${className}`.trim()} aria-label={title || 'Chart'}>
	<header class="ch-head">
		<div class="ch-head-copy">
			{#if title}
				<h3 class="ch-title">{title}</h3>
			{/if}
			<p class="ch-readout" data-active={activeIndex !== null ? 'true' : undefined}>{summaryText}</p>
		</div>
		<Segmented
			size="sm"
			ariaLabel={modeAriaLabel}
			options={[
				{ value: 'chart', label: chartLabel },
				{ value: 'table', label: tableLabel },
			]}
			bind:value={mode}
		/>
	</header>

	{#if mode === 'table'}
		<div class="ch-scroll" data-nv-scroll role="region" aria-label={title || 'Chart table'}>
			<table class="ch-table">
				<thead>
					<tr>
						<th scope="col">Label</th>
						{#each series as s, idx (idx)}
							<th scope="col">{s.name}</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each labels as label, rowIdx (rowIdx)}
						<tr>
							<th scope="row">{label}</th>
							{#each series as s, sIdx (sIdx)}
								<td>{formatValue(s.values[rowIdx] ?? 0)}</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{:else if chart === 'donut'}
		<div class="ch-donut-wrap">
			<div class="ch-donut-figure">
				<svg viewBox="0 0 160 160" class="ch-donut-svg" role="img" aria-label={title || 'Donut chart'}>
					<circle cx="80" cy="80" r="58" fill="none" stroke="var(--nv-surface-2)" stroke-width="16" />
					{#each donutSlices as slice, idx (idx)}
						<circle
							cx="80"
							cy="80"
							r="58"
							fill="none"
							stroke={slice.color}
							stroke-width={activeIndex === idx ? 19 : 16}
							stroke-dasharray={slice.dashArray}
							stroke-dashoffset={slice.dashOffset}
							stroke-linecap="butt"
							transform="rotate(-90 80 80)"
							class="ch-slice"
							opacity={activeIndex === null || activeIndex === idx ? 1 : 0.38}
						/>
					{/each}
				</svg>
				<div class="ch-donut-center" aria-hidden="true">
					<strong class="ch-donut-val">
						{activeDonut ? `${activeDonut.percent}%` : formatCompact(donutTotal)}
					</strong>
					<span class="ch-donut-sub">{activeDonut ? activeDonut.label : totalLabel}</span>
				</div>
			</div>
			<ul class="ch-legend-list">
				{#each donutSlices as slice, idx (idx)}
					<li>
						<button
							type="button"
							class="ch-legend-btn"
							data-active={activeIndex === idx}
							onmouseenter={() => (activeIndex = idx)}
							onmouseleave={() => (activeIndex = null)}
							onclick={() => (activeIndex = activeIndex === idx ? null : idx)}
						>
							<span class="ch-swatch" style={`background:${slice.color}`} aria-hidden="true"></span>
							<span class="ch-leg-name">{slice.label}</span>
							<span class="ch-leg-val">{formatValue(slice.value)}</span>
							<span class="ch-leg-pct">{slice.percent}%</span>
						</button>
					</li>
				{/each}
			</ul>
		</div>
	{:else if chart === 'line'}
		<div class="ch-plot">
			<svg viewBox={`0 0 ${lineData.width} ${lineData.height}`} class="ch-line-svg" role="img" aria-label={title || 'Line chart'}>
				<defs>
					{#each lineData.paths as path, pIdx (pIdx)}
						<linearGradient id={`${gradId}-${pIdx}`} x1="0" y1="0" x2="0" y2="1">
							<stop offset="0%" stop-color={path.color} stop-opacity="0.22" />
							<stop offset="100%" stop-color={path.color} stop-opacity="0" />
						</linearGradient>
					{/each}
				</defs>
				{#each [0, 0.5, 1] as frac, tIdx (tIdx)}
					{@const y = lineData.padTop + frac * lineData.innerH}
					<line
						x1={lineData.padStart}
						x2={lineData.width - lineData.padEnd}
						y1={y}
						y2={y}
						stroke={tIdx === 2 ? 'var(--nv-border-strong)' : 'var(--nv-border)'}
						stroke-dasharray={tIdx === 2 ? undefined : '3 3'}
					/>
					<text
						x={lineData.padStart - 8}
						y={y + 3.5}
						text-anchor="end"
						class="ch-svg-tick"
					>
						{formatCompact(yTicks[tIdx])}
					</text>
				{/each}
				{#if activeIndex !== null && lineData.xPositions[activeIndex] !== undefined}
					<line
						x1={lineData.xPositions[activeIndex]}
						x2={lineData.xPositions[activeIndex]}
						y1={lineData.padTop}
						y2={lineData.padTop + lineData.innerH}
						stroke="var(--nv-border-strong)"
						stroke-dasharray="2 2"
					/>
				{/if}
				{#each lineData.paths as path, pIdx (pIdx)}
					{#if path.area && series.length === 1}
						<path d={path.area} fill={`url(#${gradId}-${pIdx})`} />
					{/if}
					<path d={path.d} fill="none" stroke={path.color} stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round" />
					{#each path.pts as pt, idx (idx)}
						<circle
							cx={pt.x}
							cy={pt.y}
							r={activeIndex === idx ? 5 : 3}
							fill={activeIndex === idx ? 'var(--nv-surface)' : path.color}
							stroke={path.color}
							stroke-width={activeIndex === idx ? 2.5 : 0}
							class="ch-dot"
						/>
					{/each}
				{/each}
			</svg>
			<div class="ch-x-axis">
				{#each labels as label, idx (idx)}
					<button
						type="button"
						class="ch-x-btn"
						data-active={activeIndex === idx}
						onmouseenter={() => (activeIndex = idx)}
						onmouseleave={() => (activeIndex = null)}
						onclick={() => (activeIndex = activeIndex === idx ? null : idx)}
					>
						{label}
					</button>
				{/each}
			</div>
			{#if series.length > 1}
				<div class="ch-series-bar">
					{#each series as s, idx (idx)}
						<span class="ch-series-item">
							<span class="ch-swatch" style={`background:${TONES[idx % TONES.length]}`} aria-hidden="true"></span>
							<span>{s.name}</span>
						</span>
					{/each}
				</div>
			{/if}
		</div>
	{:else}
		<div class="ch-plot">
			<div class="ch-bar-frame">
				<div class="ch-y-col" aria-hidden="true">
					{#each yTicks as tick, idx (idx)}
						<span class="ch-y-tick">{formatCompact(tick)}</span>
					{/each}
				</div>
				<div class="ch-bar-stage">
					<div class="ch-gridlines" aria-hidden="true">
						<span class="ch-gridline"></span>
						<span class="ch-gridline"></span>
						<span class="ch-gridline ch-baseline"></span>
					</div>
					<div class="ch-bars" role="img" aria-label={title || 'Bar chart'}>
						{#each labels as label, idx (idx)}
							{@const isDimmed = activeIndex !== null && activeIndex !== idx}
							<button
								type="button"
								class="ch-bar-col"
								data-active={activeIndex === idx}
								data-dimmed={isDimmed ? 'true' : undefined}
								onclick={() => (activeIndex = activeIndex === idx ? null : idx)}
								onmouseenter={() => (activeIndex = idx)}
								onmouseleave={() => (activeIndex = null)}
							>
								<span class="ch-bar-group">
									{#each series as s, sIdx (sIdx)}
										{@const pct = Math.max(3, Math.round(((s.values[idx] ?? 0) / niceMax) * 100))}
										<span
											class="ch-bar-fill"
											style={`height:${pct}%;background:${TONES[sIdx % TONES.length]}`}
											title={`${label} · ${s.name}: ${formatValue(s.values[idx] ?? 0)}`}
										></span>
									{/each}
								</span>
								<span class="ch-bar-label">{label}</span>
							</button>
						{/each}
					</div>
				</div>
			</div>
			{#if series.length > 1}
				<div class="ch-series-bar">
					{#each series as s, idx (idx)}
						<span class="ch-series-item">
							<span class="ch-swatch" style={`background:${TONES[idx % TONES.length]}`} aria-hidden="true"></span>
							<span>{s.name}</span>
						</span>
					{/each}
				</div>
			{/if}
		</div>
	{/if}
</section>

<style>
	.ch-card {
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

	.ch-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ch-head-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 3px;
	}

	.ch-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.ch-readout {
		margin: 0;
		min-height: 18px;
		font-size: var(--nv-text-meta);
		line-height: 1.4;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		transition: color var(--nv-dur-fast) ease;
	}

	.ch-readout[data-active='true'] {
		color: var(--nv-text);
	}

	.ch-plot {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
	}

	.ch-bar-frame {
		display: grid;
		grid-template-columns: 38px minmax(0, 1fr);
		gap: 10px;
		align-items: stretch;
	}

	.ch-y-col {
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		padding-bottom: 24px;
		text-align: end;
	}

	.ch-y-tick {
		font-size: var(--nv-text-meta);
		line-height: 1;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ch-bar-stage {
		position: relative;
		min-width: 0;
	}

	.ch-gridlines {
		position: absolute;
		inset: 0 0 24px 0;
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		pointer-events: none;
	}

	.ch-gridline {
		width: 100%;
		border-top: 1px dashed var(--nv-border);
	}

	.ch-baseline {
		border-top-style: solid;
		border-top-color: var(--nv-border-strong);
	}

	.ch-bars {
		position: relative;
		z-index: 1;
		display: grid;
		grid-auto-flow: column;
		grid-auto-columns: minmax(40px, 1fr);
		gap: 8px;
		align-items: end;
		overflow-x: auto;
	}

	.ch-bar-col {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		padding: 0 2px;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: opacity var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ch-bar-col:active {
		transform: scale(0.97);
	}

	.ch-bar-col[data-dimmed='true'] {
		opacity: 0.42;
	}

	.ch-bar-group {
		display: flex;
		width: 100%;
		height: 144px;
		align-items: flex-end;
		justify-content: center;
		gap: 4px;
	}

	.ch-bar-fill {
		width: 100%;
		max-width: 22px;
		border-radius: 4px 4px 0 0;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ch-bar-col[data-active='true'] .ch-bar-label {
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ch-bar-label {
		height: 18px;
		font-size: var(--nv-text-meta);
		line-height: 18px;
		color: var(--nv-text-3);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		max-width: 100%;
	}

	.ch-line-svg {
		width: 100%;
		height: auto;
		display: block;
	}

	.ch-svg-tick {
		fill: var(--nv-text-3);
		font-size: 10.5px;
		font-variant-numeric: tabular-nums;
	}

	.ch-dot,
	.ch-slice {
		transition: opacity var(--nv-dur-fast) ease, stroke-width var(--nv-dur-fast) ease;
	}

	.ch-x-axis {
		display: flex;
		justify-content: space-between;
		gap: 4px;
		padding-inline-start: 38px;
		overflow-x: auto;
	}

	.ch-x-btn {
		min-height: 30px;
		padding: 2px 8px;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		cursor: pointer;
		white-space: nowrap;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ch-x-btn:active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.ch-x-btn:hover {
			color: var(--nv-text);
		}
	}

	.ch-x-btn[data-active='true'] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ch-donut-wrap {
		display: flex;
		align-items: center;
		gap: 22px;
		padding: 16px;
	}

	.ch-donut-figure {
		position: relative;
		width: 148px;
		height: 148px;
		flex-shrink: 0;
	}

	.ch-donut-svg {
		width: 100%;
		height: 100%;
		display: block;
	}

	.ch-donut-center {
		position: absolute;
		inset: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: 24px;
		text-align: center;
		pointer-events: none;
	}

	.ch-donut-val {
		font-size: var(--nv-text-kpi);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.15;
		letter-spacing: -0.02em;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.ch-donut-sub {
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.ch-legend-list {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 4px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.ch-legend-btn {
		display: flex;
		width: 100%;
		min-height: 36px;
		align-items: center;
		gap: 8px;
		padding: 6px 10px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		font-size: var(--nv-text-body);
		color: var(--nv-text);
		cursor: pointer;
		text-align: start;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ch-legend-btn:active {
		transform: scale(0.985);
	}

	@media (hover: hover) and (pointer: fine) {
		.ch-legend-btn:hover {
			background: var(--nv-surface-hover);
		}
	}

	.ch-legend-btn[data-active='true'] {
		background: var(--nv-surface-2);
	}

	.ch-leg-name {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ch-leg-val {
		font-size: var(--nv-text-body);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
		flex-shrink: 0;
	}

	.ch-leg-pct {
		min-width: 34px;
		text-align: end;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.ch-series-bar {
		display: flex;
		flex-wrap: wrap;
		gap: 14px;
		padding-top: 8px;
		border-top: 1px solid var(--nv-border);
	}

	.ch-series-item {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.ch-swatch {
		width: 8px;
		height: 8px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
	}

	.ch-scroll {
		width: 100%;
		max-width: 100%;
		overflow-x: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
	}

	.ch-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--nv-text-body);
		font-variant-numeric: tabular-nums;
	}

	.ch-table th,
	.ch-table td {
		padding: 10px 16px;
		text-align: start;
		border-bottom: 1px solid var(--nv-border);
		white-space: nowrap;
	}

	.ch-table thead th {
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-3);
		background: var(--nv-rail);
	}

	.ch-table tbody th {
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.ch-table tbody tr:last-child th,
	.ch-table tbody tr:last-child td {
		border-bottom: 0;
	}

	@container (max-width: 420px) {
		.ch-head {
			flex-direction: column;
			align-items: stretch;
			gap: 10px;
			padding: 12px 14px;
		}

		.ch-plot {
			padding: 14px;
		}

		.ch-bar-frame {
			grid-template-columns: 30px minmax(0, 1fr);
			gap: 6px;
		}

		.ch-x-axis {
			padding-inline-start: 0;
		}

		.ch-x-btn {
			min-height: 40px;
			padding: 4px 10px;
		}

		.ch-legend-btn {
			min-height: 44px;
		}

		.ch-donut-wrap {
			flex-direction: column;
			align-items: center;
			gap: 14px;
			padding: 14px;
		}

		.ch-legend-list {
			width: 100%;
		}
	}
</style>
