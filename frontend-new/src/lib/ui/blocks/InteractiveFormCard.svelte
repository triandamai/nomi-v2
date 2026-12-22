<script lang="ts">
	import { tick } from 'svelte';
	import { ArrowUpRight, Check, ShoppingBag } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '../primitives/Badge.svelte';
	import Button from '../primitives/Button.svelte';
	import Checkbox from '../primitives/Checkbox.svelte';
	import Input from '../primitives/Input.svelte';
	import Select from '../primitives/Select.svelte';
	import Textarea from '../primitives/Textarea.svelte';

	export type SchemaFormField = {
		key: string;
		label: string;
		type: 'text' | 'textarea' | 'number' | 'date' | 'time' | 'select' | 'multiselect' | 'checkbox';
		required?: boolean;
		options?: string[];
		placeholder?: string;
		initial?: string | number | boolean;
	};

	export type SelectionRow = {
		name: string;
		detail?: string;
		amount?: string;
		numericAmount?: number;
	};

	export type CartLine = {
		name: string;
		detail?: string;
		quantity: number;
		price: string;
		available?: boolean;
		swap?: string;
	};

	type Props = {
		kind: 'form' | 'selection' | 'cart';
		agent?: CrewId;
		title?: string;
		intro?: string;
		fields?: SchemaFormField[];
		submitLabel?: string;
		question?: string;
		items?: SelectionRow[];
		initialSelected?: boolean[];
		confirmLabel?: string;
		per?: string;
		store?: string;
		cartItems?: CartLine[];
		subtotal?: string;
		delivery?: string;
		total?: string;
		note?: string;
		checkoutHref?: string;
		checkoutLabel?: string;
		onSubmitForm?: (values: Record<string, string | string[] | boolean>) => void;
		onConfirmSelection?: (selectedIndices: number[]) => void;
		class?: string;
	};

	let {
		kind,
		agent = 'nomi',
		title = '',
		intro,
		fields = [],
		submitLabel = 'Send details',
		question = '',
		items = [],
		initialSelected = [],
		confirmLabel = 'Confirm',
		per,
		store = '',
		cartItems = [],
		subtotal = '',
		delivery,
		total = '',
		note,
		checkoutHref = '',
		checkoutLabel = 'Continue to checkout',
		onSubmitForm,
		onConfirmSelection,
		class: className = '',
	}: Props = $props();

	let values = $state<Record<string, string | string[] | boolean>>({});
	let errors = $state<Record<string, string>>({});
	let formSubmitted = $state(false);
	let checked = $state<boolean[]>([]);
	let selectionSubmitted = $state(false);
	let formEl = $state<HTMLFormElement>();

	$effect(() => {
		if (kind === 'form' && Object.keys(values).length === 0 && fields.length > 0) {
			const init: Record<string, string | string[] | boolean> = {};
			for (const field of fields) {
				if (field.type === 'checkbox') init[field.key] = Boolean(field.initial);
				else if (field.type === 'multiselect') init[field.key] = [];
				else init[field.key] = field.initial !== undefined ? String(field.initial) : '';
			}
			values = init;
		}
	});

	$effect(() => {
		if (kind === 'selection' && checked.length === 0 && items.length > 0) {
			checked = items.map((_, idx) => Boolean(initialSelected[idx]));
		}
	});

	const selectedIndices = $derived(checked.flatMap((on, idx) => (on ? [idx] : [])));
	const selectedNumericTotal = $derived.by(() => {
		let sum = 0;
		let any = false;
		for (const idx of selectedIndices) {
			const num = items[idx]?.numericAmount;
			if (typeof num === 'number' && Number.isFinite(num)) {
				sum += num;
				any = true;
			}
		}
		return any ? new Intl.NumberFormat().format(sum) : null;
	});

	function isFullSpanField(field: SchemaFormField): boolean {
		return field.type === 'textarea' || field.type === 'multiselect' || field.type === 'checkbox';
	}

	const shortFieldCount = $derived(fields.filter((f) => !isFullSpanField(f)).length);

	function toggleMulti(key: string, option: string) {
		const cur = Array.isArray(values[key]) ? (values[key] as string[]) : [];
		const next = cur.includes(option) ? cur.filter((x) => x !== option) : [...cur, option];
		values = { ...values, [key]: next };
	}

	async function handleFormSubmit(event: SubmitEvent) {
		event.preventDefault();
		const nextErrors: Record<string, string> = {};
		for (const field of fields) {
			if (!field.required) continue;
			const val = values[field.key];
			const empty =
				Array.isArray(val) ? val.length === 0 : typeof val === 'boolean' ? !val : !String(val ?? '').trim();
			if (empty) nextErrors[field.key] = `Enter ${field.label.toLowerCase()}`;
		}
		errors = nextErrors;
		if (Object.keys(nextErrors).length > 0) {
			await tick();
			const firstInvalid = formEl?.querySelector<HTMLElement>('[aria-invalid="true"]');
			firstInvalid?.focus();
			return;
		}
		formSubmitted = true;
		onSubmitForm?.({ ...values });
	}
</script>

<section class={`if-card ${className}`.trim()} data-kind={kind} aria-label={title || question || kind}>
	{#if kind === 'form'}
		<header class="if-head">
			<div class="if-head-left">
				<span class="if-mascot" aria-hidden="true">
					<Mascot {agent} size={32} live mood={formSubmitted ? 'happy' : 'idle'} />
				</span>
				<div class="if-titles">
					<h3 class="if-title">{title || 'Details needed'}</h3>
					{#if intro}
						<p class="if-sub">{intro}</p>
					{/if}
				</div>
			</div>
			{#if formSubmitted}
				<Badge tone="accent">Sent</Badge>
			{/if}
		</header>
		<form bind:this={formEl} class="if-form" onsubmit={handleFormSubmit} novalidate>
			<div class="if-form-fields">
				{#each fields as field (field.key)}
					<div class="if-field-cell" data-span={isFullSpanField(field) || shortFieldCount <= 1 ? 'full' : undefined}>
						{#if field.type === 'textarea'}
							<Textarea
								label={field.label}
								placeholder={field.placeholder}
								error={errors[field.key]}
								value={String(values[field.key] ?? '')}
								oninput={(v) => (values = { ...values, [field.key]: v })}
							/>
						{:else if field.type === 'select'}
							<Select
								label={field.label}
								options={(field.options ?? []).map((opt) => ({ value: opt, label: opt }))}
								value={String(values[field.key] ?? field.options?.[0] ?? '')}
								onchange={(v) => (values = { ...values, [field.key]: v })}
							/>
						{:else if field.type === 'multiselect'}
							<fieldset class="if-multi">
								<legend class="if-legend">{field.label}</legend>
								<div class="if-chips">
									{#each field.options ?? [] as opt (opt)}
										{@const on = Array.isArray(values[field.key]) && (values[field.key] as string[]).includes(opt)}
										<button
											type="button"
											class="if-chip"
											aria-pressed={on}
											data-active={on}
											onclick={() => toggleMulti(field.key, opt)}
										>
											{#if on}<Icon icon={Check} size={12} />{/if}
											<span>{opt}</span>
										</button>
									{/each}
								</div>
								{#if errors[field.key]}
									<span class="if-err" role="alert">{errors[field.key]}</span>
								{/if}
							</fieldset>
						{:else if field.type === 'checkbox'}
							<Checkbox
								label={field.label}
								checked={Boolean(values[field.key])}
								onchange={(v) => (values = { ...values, [field.key]: v })}
							/>
						{:else if field.type === 'date' || field.type === 'time' || field.type === 'number'}
							<label class="if-native-field">
								<span class="if-label">{field.label}</span>
								<input
									type={field.type}
									class="if-native-input"
									placeholder={field.placeholder}
									required={field.required}
									aria-invalid={errors[field.key] ? 'true' : undefined}
									value={String(values[field.key] ?? '')}
									oninput={(e) => (values = { ...values, [field.key]: e.currentTarget.value })}
								/>
								{#if errors[field.key]}
									<span class="if-err" role="alert">{errors[field.key]}</span>
								{/if}
							</label>
						{:else}
							<Input
								label={field.label}
								placeholder={field.placeholder}
								required={field.required}
								error={errors[field.key]}
								value={String(values[field.key] ?? '')}
								oninput={(v) => (values = { ...values, [field.key]: v })}
							/>
						{/if}
					</div>
				{/each}
			</div>
			<footer class="if-foot if-form-foot">
				<Button type="submit" variant="primary" size="sm" disabled={formSubmitted}>
					{submitLabel}
				</Button>
			</footer>
		</form>
	{:else if kind === 'selection'}
		<header class="if-head">
			<div class="if-head-left">
				<Mascot {agent} size={20} live mood={selectionSubmitted ? 'happy' : 'idle'} />
				<h3 class="if-title">{question}</h3>
			</div>
			<Badge tone="neutral">{selectedIndices.length} selected</Badge>
		</header>
		<ul class="if-list">
			{#each items as item, idx (idx)}
				<li class="if-sel-row">
					<button
						type="button"
						class="if-sel-btn"
						role="checkbox"
						aria-checked={Boolean(checked[idx])}
						data-active={Boolean(checked[idx])}
						onclick={() => (checked = checked.map((v, i) => (i === idx ? !v : v)))}
					>
						<span class="if-box" aria-hidden="true">
							{#if checked[idx]}<Icon icon={Check} size={12} />{/if}
						</span>
						<span class="if-sel-copy">
							<span class="if-sel-name">{item.name}</span>
							{#if item.detail}
								<span class="if-sel-detail">{item.detail}</span>
							{/if}
						</span>
						{#if item.amount}
							<span class="if-amount">{item.amount}</span>
						{/if}
					</button>
				</li>
			{/each}
		</ul>
		<footer class="if-foot">
			<div>
				{#if selectedNumericTotal}
					<span class="if-total-val">{selectedNumericTotal}{#if per} / {per}{/if}</span>
				{:else}
					<span class="if-total-meta">{selectedIndices.length} of {items.length} selected</span>
				{/if}
			</div>
			<Button
				variant="primary"
				size="sm"
				disabled={selectionSubmitted || selectedIndices.length === 0}
				onclick={() => {
					selectionSubmitted = true;
					onConfirmSelection?.(selectedIndices);
				}}
			>
				{confirmLabel}
			</Button>
		</footer>
	{:else}
		<header class="if-head">
			<div class="if-head-left">
				<span class="if-bag" aria-hidden="true"><Icon icon={ShoppingBag} size={15} /></span>
				<div class="if-titles">
					<h3 class="if-title">{title}</h3>
					{#if store}<span class="if-sub">{store}</span>{/if}
				</div>
			</div>
		</header>
		<ul class="if-list">
			{#each cartItems as item, idx (idx)}
				<li class="if-cart-row" data-out={item.available === false ? 'true' : undefined}>
					<div class="if-sel-copy">
						<div class="if-cart-top">
							<span class="if-sel-name">{item.name}</span>
							<span class="if-qty">×{item.quantity}</span>
							{#if item.available === false}
								<Badge tone="warn">Out of stock</Badge>
							{/if}
						</div>
						{#if item.detail}
							<span class="if-sel-detail">{item.detail}</span>
						{/if}
						{#if item.swap}
							<span class="if-swap">Suggested replacement: {item.swap}</span>
						{/if}
					</div>
					<span class="if-amount">{item.price}</span>
				</li>
			{/each}
		</ul>
		<div class="if-summary">
			<div class="if-sum-row">
				<span>Subtotal</span>
				<span>{subtotal}</span>
			</div>
			{#if delivery}
				<div class="if-sum-row">
					<span>Delivery</span>
					<span>{delivery}</span>
				</div>
			{/if}
			<div class="if-sum-row if-sum-total">
				<span>Total</span>
				<span>{total}</span>
			</div>
		</div>
		<footer class="if-foot">
			{#if note}
				<span class="if-total-meta">{note}</span>
			{/if}
			{#if checkoutHref}
				<Button variant="primary" size="sm" href={checkoutHref} target="_blank">
					<span>{checkoutLabel}</span>
					<Icon icon={ArrowUpRight} size={13} />
				</Button>
			{/if}
		</footer>
	{/if}
</section>

<style>
	.if-card {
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

	.if-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 14px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.if-head-left {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 12px;
	}

	.if-mascot {
		display: inline-flex;
		flex-shrink: 0;
	}

	.if-bag {
		display: inline-flex;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
	}

	.if-titles {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.if-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
	}

	.if-sub {
		margin: 0;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.if-form {
		display: flex;
		flex-direction: column;
	}

	.if-form-fields {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 14px 16px;
		padding: 16px;
	}

	.if-field-cell {
		min-width: 0;
	}

	.if-field-cell[data-span='full'] {
		grid-column: 1 / -1;
	}

	.if-multi {
		display: flex;
		flex-direction: column;
		gap: 7px;
		margin: 0;
		padding: 0;
		border: 0;
	}

	.if-legend,
	.if-label {
		font-size: var(--nv-text-meta);
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.if-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.if-chip {
		display: inline-flex;
		min-height: 34px;
		align-items: center;
		gap: 5px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.if-chip:active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.if-chip:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.if-chip[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.if-native-field {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 6px;
	}

	.if-native-input {
		width: 100%;
		min-height: 36px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-input-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: 13.5px;
		font-variant-numeric: tabular-nums;
		transition: border-color var(--nv-dur-fast) ease, box-shadow var(--nv-dur-fast) ease;
	}

	.if-native-input:focus-visible {
		border-color: var(--nv-accent);
		box-shadow: 0 0 0 3px var(--nv-accent-soft);
	}

	.if-err {
		font-size: var(--nv-text-meta);
		color: var(--nv-danger);
	}

	.if-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.if-sel-row,
	.if-cart-row {
		border-bottom: 1px solid var(--nv-border);
	}

	.if-sel-row:last-child,
	.if-cart-row:last-child {
		border-bottom: 0;
	}

	.if-sel-btn {
		display: flex;
		width: 100%;
		min-height: 44px;
		align-items: center;
		gap: 10px;
		padding: 10px 14px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.if-sel-btn:hover {
			background: var(--nv-surface-hover);
		}
	}

	.if-sel-btn[data-active='true'] {
		background: color-mix(in oklab, var(--nv-accent-soft) 36%, transparent);
	}

	.if-box {
		display: inline-flex;
		width: 18px;
		height: 18px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: 5px;
		border: 1.5px solid var(--nv-border-strong);
		color: var(--nv-accent-ink);
	}

	.if-sel-btn[data-active='true'] .if-box {
		border-color: var(--nv-accent);
		background: var(--nv-accent);
	}

	.if-cart-row {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 14px;
	}

	.if-cart-row[data-out='true'] .if-sel-name {
		color: var(--nv-text-3);
		text-decoration: line-through;
	}

	.if-cart-top {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.if-sel-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.if-sel-name {
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text);
	}

	.if-sel-detail,
	.if-qty {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}

	.if-swap {
		font-size: var(--nv-text-meta);
		color: var(--nv-accent-text);
	}

	.if-amount {
		flex-shrink: 0;
		font-size: var(--nv-text-body);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.if-summary {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.if-sum-row {
		display: flex;
		justify-content: space-between;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.if-sum-total {
		padding-top: 4px;
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.if-foot {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 10px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.if-foot.if-form-foot {
		justify-content: flex-end;
	}

	.if-total-val {
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.if-total-meta {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	@container (max-width: 440px) {
		.if-head {
			padding: 14px;
		}

		.if-form-fields {
			grid-template-columns: minmax(0, 1fr);
			gap: 12px;
			padding: 14px;
		}

		.if-native-input {
			min-height: 44px;
			font-size: 16px;
		}

		.if-chip {
			min-height: 40px;
			padding: 0 14px;
		}

		.if-foot {
			flex-direction: column;
			align-items: stretch;
			gap: 10px;
			padding: 12px 14px;
		}

		.if-foot :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}
	}
</style>
