<script lang="ts">
	import { tick } from 'svelte';
	import {
		Activity,
		ArrowUp,
		ArrowUpRight,
		Check,
		CheckCircle2,
		ChevronDown,
		ChevronLeft,
		ChevronUp,
		Circle,
		Code2,
		Database,
		Download,
		ExternalLink,
		Eye,
		FileCode,
		Globe,
		History,
		KeyRound,
		LayoutGrid,
		Monitor,
		Palette,
		Plus,
		Receipt,
		RefreshCw,
		Rocket,
		RotateCcw,
		Settings,
		Share2,
		Smartphone,
		Square,
		SquareKanban,
		SquareTerminal,
		Users,
		X,
		Lock,
	} from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Prose from '$lib/ds/thread/Prose.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import type { AppTool, NomiRedesignStore } from '../store.svelte';
	import ThinkingTimeline from '../components/ThinkingTimeline.svelte';
	import ModelPicker from '../components/ModelPicker.svelte';

	type Props = { store: NomiRedesignStore };
	let { store }: Props = $props();

	let buildDraft = $state('');
	let milestonesOpen = $state(false);
	let versionMenuOpen = $state(false);
	let selectedFileIdx = $state(0);
	let selectedTableIdx = $state(0);
	let dbEnv = $state<'dev' | 'prod'>('dev');
	let monitorRange = $state<'1h' | '24h' | '7d'>('24h');
	let previewRoute = $state<'register' | 'orders'>('register');
	let previewReloadKey = $state(0);
	let chatWidth = $state(350);
	let resizing = $state(false);
	let shellEl = $state<HTMLDivElement>();
	let builderScroller = $state<HTMLDivElement>();

	function startResize(event: PointerEvent) {
		event.preventDefault();
		const target = event.currentTarget as HTMLElement;
		target.setPointerCapture(event.pointerId);
		resizing = true;
	}

	function moveResize(event: PointerEvent) {
		if (!resizing || !shellEl) return;
		const rect = shellEl.getBoundingClientRect();
		const raw = event.clientX - rect.left;
		const maxAllowed = Math.min(620, Math.max(290, rect.width - 590));
		chatWidth = Math.round(Math.max(270, Math.min(maxAllowed, raw)));
	}

	function endResize(event: PointerEvent) {
		if (!resizing) return;
		resizing = false;
		const target = event.currentTarget as HTMLElement;
		if (target.hasPointerCapture(event.pointerId)) target.releasePointerCapture(event.pointerId);
	}

	function onHandleKey(event: KeyboardEvent) {
		if (event.key === 'ArrowLeft') {
			event.preventDefault();
			chatWidth = Math.max(270, chatWidth - 24);
		} else if (event.key === 'ArrowRight') {
			event.preventDefault();
			chatWidth = Math.min(620, chatWidth + 24);
		}
	}
	let cart = $state([
		{ name: 'Es Kopi Susu Gula Aren', price: 24000, qty: 2 },
		{ name: 'Croissant Butter', price: 28000, qty: 1 },
	]);
	let demoOrders = $state([
		{ id: '#0048', customer: 'Dina R.', method: 'QRIS', total: 76000, status: 'Paid' as 'Paid' | 'Void', time: '14:04' },
		{ id: '#0047', customer: 'Raka P.', method: 'Cash', total: 48000, status: 'Paid' as 'Paid' | 'Void', time: '13:49' },
	]);
	let activeReceiptId = $state('#0048');

	const app = $derived(store.activeApp);
	const currentFile = $derived(app.files[selectedFileIdx] ?? app.files[0]);

	const MOBILE_TOOLS: { id: AppTool; label: string; icon: typeof Eye }[] = [
		{ id: 'preview', label: 'Preview', icon: Eye },
		{ id: 'design', label: 'Design', icon: Palette },
		{ id: 'code', label: 'Code', icon: Code2 },
		{ id: 'database', label: 'Database', icon: Database },
		{ id: 'deployments', label: 'Deployments', icon: History },
		{ id: 'issues', label: 'Issues', icon: SquareKanban },
		{ id: 'monitor', label: 'Monitor', icon: Activity },
		{ id: 'domain', label: 'Domain', icon: Globe },
		{ id: 'team', label: 'Team', icon: Users },
		{ id: 'secrets', label: 'Secrets', icon: KeyRound },
		{ id: 'settings', label: 'Settings', icon: Settings },
	];

	const activeToolLabel = $derived(
		MOBILE_TOOLS.find((t) => t.id === store.activeAppTool)?.label ?? 'Preview',
	);

	let pinned = true;
	let lastTop = 0;
	let seen = '';

	function followStream(event: Event) {
		const el = event.currentTarget as HTMLElement;
		const top = el.scrollTop;
		if (el.scrollHeight - top - el.clientHeight < 80) pinned = true;
		else if (top < lastTop) pinned = false;
		lastTop = top;
	}

	$effect(() => {
		const shape = `${app.chat.length}:${store.streaming}:${store.liveSteps?.length ?? 0}`;
		const changed = shape !== seen;
		seen = shape;
		if (!builderScroller || !changed || !pinned) return;
		const el = builderScroller;
		void tick().then(() => {
			const smooth = !window.matchMedia('(prefers-reduced-motion: reduce)').matches;
			el.scrollTo({ top: el.scrollHeight, behavior: smooth ? 'smooth' : 'auto' });
		});
	});
	const currentTable = $derived(app.tables[selectedTableIdx] ?? app.tables[0]);
	const cartTotal = $derived(cart.reduce((sum, item) => sum + item.price * item.qty, 0));
	const activeReceipt = $derived(demoOrders.find((o) => o.id === activeReceiptId) ?? demoOrders[0]);

	function formatIdr(amount: number): string {
		return `Rp ${amount.toLocaleString('id-ID')}`;
	}

	function sendPrompt(text = buildDraft) {
		const clean = text.trim();
		if (!clean || store.streaming) return;
		pinned = true;
		store.sendBuildPrompt(clean);
		buildDraft = '';
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && !event.shiftKey) {
			event.preventDefault();
			sendPrompt();
		}
	}

	function addDrink(name: string, price: number) {
		const existing = cart.find((c) => c.name === name);
		if (existing) existing.qty += 1;
		else cart = [...cart, { name, price, qty: 1 }];
	}

	function completeQrisSale() {
		if (cartTotal <= 0) return;
		const nextId = `#00${49 + demoOrders.length}`;
		demoOrders = [
			{ id: nextId, customer: 'Walk-in', method: 'QRIS', total: cartTotal, status: 'Paid', time: 'Just now' },
			...demoOrders,
		];
		activeReceiptId = nextId;
		previewRoute = 'orders';
		cart = [];
		store.toast(`Order ${nextId} recorded`, 'Receipt is live in the Orders tab');
	}

	function voidOrder(id: string) {
		demoOrders = demoOrders.map((o) => (o.id === id ? { ...o, status: 'Void' } : o));
		store.toast(`Order ${id} voided`, 'Kept in history with VOID stamp', 'info');
	}
</script>

<div bind:this={shellEl} class="build-shell" data-resizing={resizing} data-mobile-pane={store.mobileBuildPane}>
	<div class="m-build-bar">
		<div class="m-build-top">
			<div class="m-build-id">
				{#if !store.demo}
					<button type="button" class="m-back" aria-label="Back to apps" onclick={() => store.openAppsList()}>
						<Icon icon={ChevronLeft} size={18} />
					</button>
				{/if}
				<Mascot agent={app.agent} size={20} live mood={store.streaming ? 'thinking' : 'idle'} />
				<span class="m-app-name">{app.name}</span>
			</div>
			<div class="m-build-actions">
				{#if !store.demo}
					<button
						type="button"
						class="m-tool-trigger"
						aria-label="Workspace tools"
						onclick={() => (store.mobileToolsOpen = true)}
					>
						<Icon icon={LayoutGrid} size={15} />
					</button>
				{/if}
				<button type="button" class="m-publish-btn" disabled={store.demo !== null && !app.previewSrc} onclick={() => (store.publishOpen = true)}>
					<Icon icon={Rocket} size={13} />
					<span>Publish</span>
					{#if app.unpublishedChanges > 0}
						<span class="m-pub-count">{app.unpublishedChanges}</span>
					{/if}
				</button>
			</div>
		</div>

		<div class="m-build-seg-row">
			<div class="m-seg" role="tablist" aria-label="Build workspace pane">
				<button
					type="button"
					role="tab"
					aria-selected={store.mobileBuildPane === 'chat'}
					class="m-seg-btn"
					onclick={() => (store.mobileBuildPane = 'chat')}
				>
					Chat
				</button>
				<button
					type="button"
					role="tab"
					aria-selected={store.mobileBuildPane === 'stage'}
					class="m-seg-btn"
					onclick={() => (store.mobileBuildPane = 'stage')}
				>
					{activeToolLabel}
				</button>
			</div>
			{#if !store.demo}
				<button
					type="button"
					class="m-console-btn"
					data-open={store.consoleOpen}
					aria-label="Toggle console"
					onclick={() => {
						store.mobileBuildPane = 'stage';
						store.consoleOpen = !store.consoleOpen;
					}}
				>
					<Icon icon={SquareTerminal} size={14} />
					<span class="m-console-dot" aria-hidden="true"></span>
				</button>
			{/if}
		</div>
	</div>

	<section class="builder-col" style:width="{chatWidth}px" aria-label="Build chat">
		<header class="builder-head">
			<div class="builder-who">
				<Mascot agent={app.agent} size={20} live mood={store.streaming ? 'thinking' : 'idle'} />
				<span class="builder-name">{app.name}</span>
				<span class="builder-ver">{app.version}</span>
			</div>
			<button type="button" class="icon-mini" title="Open deployment history" onclick={() => (store.activeAppTool = 'deployments')}>
				<Icon icon={History} size={14} />
			</button>
		</header>

		<div bind:this={builderScroller} class="builder-stream" data-nv-scroll onscroll={followStream}>
			{#each app.chat as msg (msg.id)}
				{#if msg.sender === 'user'}
					<div class="b-user">
						{#if msg.files?.length}
							<span class="quote-tag">
								<Icon icon={FileCode} size={12} />
								<span>{msg.files[0]}</span>
							</span>
						{/if}
						<p>{msg.text}</p>
					</div>
				{:else}
					<div class="b-crew">
						<div class="b-crew-head">
							<Mascot agent={msg.agent ?? app.agent} size={16} live={false} />
							<span class="b-crew-name">{store.crew.find((c) => c.id === (msg.agent ?? app.agent))?.name ?? 'Koda'}</span>
							{#if msg.elapsed}<span class="b-crew-time">{msg.elapsed}</span>{/if}
						</div>
						{#if msg.activities?.length}
							<ThinkingTimeline elapsed={msg.elapsed} steps={msg.activities} defaultOpen />
						{/if}
						{#if msg.html}
							<div class="b-prose"><Prose html={msg.html} /></div>
						{:else}
							<p class="b-prose">{msg.text}</p>
						{/if}
					</div>
				{/if}
			{/each}

			{#if app.milestones.length > 0}
				{@const latest = app.milestones[0]}
				<div class="milestone-card">
					<div class="ms-top">
						<span class="ms-ver">{latest.version}</span>
						<span class="ms-title">{latest.title}</span>
						{#if latest.current}<span class="ms-current">Current</span>{/if}
					</div>
					<div class="ms-foot">
						<span>{latest.time} · {latest.duration}</span>
						<button type="button" class="ms-link" onclick={() => (store.activeAppTool = 'deployments')}>History</button>
					</div>
				</div>
			{/if}

			{#if store.streaming}
				<div class="b-crew">
					<div class="b-crew-head">
						<Mascot agent={store.streamingAgent} size={16} live mood="thinking" />
						<span class="b-crew-name">{store.crew.find((c) => c.id === store.streamingAgent)?.name ?? 'Koda'}</span>
					</div>
					<ThinkingTimeline
						working
						defaultOpen
						steps={store.liveSteps ?? [
							{ tool: 'Analyzing', target: app.name, kind: 'read' },
							{ tool: 'Updating routes & verifying build…', kind: 'edit' },
						]}
					/>
				</div>
			{/if}
		</div>

		<div class="builder-foot">
			{#if app.nextSteps.length > 0}
				<div class="plan-drawer">
					<button type="button" class="plan-toggle" onclick={() => (milestonesOpen = !milestonesOpen)}>
						<span>{milestonesOpen ? 'Collapse milestones' : 'Show milestones'}</span>
						<Icon icon={milestonesOpen ? ChevronDown : ChevronUp} size={13} />
					</button>
					{#if milestonesOpen}
						<div class="plan-items">
							{#each app.nextSteps as step (step.id)}
								<button
									type="button"
									class="plan-row"
									data-done={step.done}
									onclick={() => {
										if (!step.done) buildDraft = step.prompt;
									}}
								>
									<Icon icon={step.done ? CheckCircle2 : Circle} size={13} />
									<span>{step.label}</span>
								</button>
							{/each}
						</div>
					{/if}
				</div>
			{/if}

			{#if store.demo?.allowance}
				<div class="demo-quota">
					<span class="demo-track" aria-hidden="true"><span class="demo-fill" style:width={`${(1 - store.demo.allowance.share) * 100}%`}></span></span>
					<span>{store.demo.allowance.left} of your {store.demo.allowance.total} demo tokens left</span>
				</div>
			{/if}
			{#if store.demo?.notice}
				<StateBanner kind={store.demo.notice.tone} title={store.demo.notice.title} detail={store.demo.notice.detail} />
			{/if}
			{#if store.demo?.locked}
				<a class="demo-waitlist" href={store.demo.waitlist}>Join the waitlist</a>
			{:else}
			<div data-nv-composer data-active={store.streaming}>
				<div class="b-composer" data-nv-composer-inner>
					{#if store.quotedFile}
						<div class="quote-chip">
							<Icon icon={FileCode} size={12} />
							<span>{store.quotedFile}</span>
							<button type="button" aria-label="Remove quote" onclick={() => (store.quotedFile = null)}>
								<Icon icon={X} size={12} />
							</button>
						</div>
					{/if}
					<textarea
						bind:value={buildDraft}
						rows="2"
						{onkeydown}
						placeholder="Ask Koda to add a feature, fix a bug, or adjust layout…"
						aria-label="Build prompt"
						class="b-input"
					></textarea>
					<div class="b-bar">
						{#if store.demo}
							<span class="demo-model"><Icon icon={Lock} size={12} />{store.currentModelLabel}</span>
						{:else}
							<ModelPicker {store} />
						{/if}
						<span class="b-spacer"></span>
						{#if store.streaming && !store.demo}
							<button type="button" class="b-send" aria-label="Stop" onclick={() => (store.streaming = false)}>
								<Icon icon={Square} size={12} />
							</button>
						{:else}
							<button type="button" class="b-send" disabled={!buildDraft.trim() || store.streaming} aria-label="Send" onclick={() => sendPrompt()}>
								<Icon icon={ArrowUp} size={14} />
							</button>
						{/if}
					</div>
				</div>
			</div>
			{/if}
		</div>
	</section>

	<button
		type="button"
		class="resize-rail"
		aria-label="Resize project chat"
		data-active={resizing}
		onpointerdown={startResize}
		onpointermove={moveResize}
		onpointerup={endResize}
		onpointercancel={endResize}
		ondblclick={() => (chatWidth = 350)}
		onkeydown={onHandleKey}
	>
		<span class="resize-bar" aria-hidden="true"></span>
	</button>

	<section class="workspace-stage" aria-label="App workspace stage">
		<header class="stage-topbar">
			<div class="stage-left">
				<div class="view-tabs" role="tablist" aria-label="Primary view">
					<button
						type="button"
						role="tab"
						aria-selected={store.activeAppTool === 'preview'}
						class="v-tab"
						onclick={() => (store.activeAppTool = 'preview')}
					>
						<Icon icon={Eye} size={13} />
						<span>Preview</span>
					</button>
					{#if !store.demo}
						<button
							type="button"
							role="tab"
							aria-selected={store.activeAppTool === 'code'}
							class="v-tab"
							onclick={() => (store.activeAppTool = 'code')}
						>
							<Icon icon={Code2} size={13} />
							<span>Code</span>
						</button>
						<button
							type="button"
							role="tab"
							aria-selected={store.activeAppTool === 'design'}
							class="v-tab"
							onclick={() => (store.activeAppTool = 'design')}
						>
							<Icon icon={Palette} size={13} />
							<span>Design</span>
						</button>
					{/if}
				</div>

				{#if store.activeAppTool === 'preview'}
					<div class="device-group">
						<button
							type="button"
							class="dev-btn"
							data-active={store.previewDevice === 'desktop'}
							aria-label="Desktop preview"
							onclick={() => (store.previewDevice = 'desktop')}
						>
							<Icon icon={Monitor} size={14} />
						</button>
						<button
							type="button"
							class="dev-btn"
							data-active={store.previewDevice === 'phone'}
							aria-label="Mobile preview"
							onclick={() => (store.previewDevice = 'phone')}
						>
							<Icon icon={Smartphone} size={14} />
						</button>
					</div>
				{/if}
			</div>

			<div class="stage-right">
				{#if !store.demo}
				<div class="ver-wrap">
					<button type="button" class="ver-btn" onclick={() => (versionMenuOpen = !versionMenuOpen)}>
						<span>{app.version}</span>
						<Icon icon={ChevronDown} size={12} />
					</button>
					{#if versionMenuOpen}
						<div class="ver-menu">
							{#each app.milestones as ms (ms.id)}
								<button
									type="button"
									class="ver-opt"
									data-active={ms.current}
									onclick={() => {
										store.restoreMilestone(ms.id);
										versionMenuOpen = false;
									}}
								>
									<span class="ver-tag">{ms.version}</span>
									<span class="ver-title">{ms.title}</span>
								</button>
							{/each}
						</div>
					{/if}
				</div>

				<button
					type="button"
					class="top-icon-btn"
					aria-label="Share live link"
					title="Share live link"
					onclick={() => store.copyLiveLink()}
				>
					<Icon icon={Share2} size={14} />
				</button>

				<button
					type="button"
					class="top-icon-btn"
					aria-label="Export full repository"
					title="Export full repository"
					onclick={() => (store.exportOpen = true)}
				>
					<Icon icon={Download} size={14} />
				</button>
				{:else if app.liveUrl}
					<button type="button" class="top-icon-btn" aria-label="Copy live link" title="Copy live link" onclick={() => store.copyLiveLink()}>
						<Icon icon={Share2} size={14} />
					</button>
				{/if}

				<button type="button" class="publish-cta" disabled={store.demo !== null && !app.previewSrc} onclick={() => (store.publishOpen = true)}>
					<Icon icon={Rocket} size={13} />
					<span>Publish</span>
					{#if app.unpublishedChanges > 0}
						<span class="pub-count">{app.unpublishedChanges}</span>
					{/if}
				</button>
			</div>
		</header>

		{#if store.activeAppTool === 'preview'}
			<div class="browser-bar">
				<button type="button" class="icon-mini" aria-label="Reload preview" onclick={() => (previewReloadKey += 1)}>
					<Icon icon={RefreshCw} size={13} />
				</button>
				<div class="url-pill">
					<span class="url-route">{app.url}/{previewRoute === 'orders' && !store.demo ? 'orders' : ''}</span>
					<button
						type="button"
						class="url-open"
						aria-label="Open live URL"
						onclick={() => store.openLiveLink()}
					>
						<Icon icon={ExternalLink} size={12} />
					</button>
				</div>
				{#if !store.demo}
					<span class="sandbox-status">
						<span class="sb-dot"></span>
						<span>Sandbox running</span>
					</span>
				{/if}
			</div>

			<div class="preview-canvas" data-nv-dot-canvas data-nv-scroll>
				{#if store.demo}
					{#key `${previewReloadKey}:${app.version}`}
						{#if app.previewSrc}
							<div class="live-app-frame demo-frame" data-device={store.previewDevice}>
								<iframe src={app.previewSrc} title={app.name}></iframe>
							</div>
						{:else}
							<div class="demo-empty">
								<Mascot agent={app.agent} size={32} live mood={store.streaming ? 'thinking' : 'idle'} />
								<span>{store.streaming ? `${store.crew.find((c) => c.id === store.streamingAgent)?.name ?? 'Koda'} is building the first page…` : 'The preview shows up here once the crew writes the first page.'}</span>
							</div>
						{/if}
					{/key}
				{:else}
				{#key previewReloadKey}
					<div class="live-app-frame" data-device={store.previewDevice}>
						<div class="demo-nav">
							<div class="demo-brand">
								<span class="demo-logo">WK</span>
								<div>
									<div class="demo-title">{app.name}</div>
									<div class="demo-sub">Kasir & Pre-order QRIS · Warung Kopi Bu Siti</div>
								</div>
							</div>
							<div class="demo-tabs">
								<button type="button" data-active={previewRoute === 'register'} onclick={() => (previewRoute = 'register')}>Register</button>
								<button type="button" data-active={previewRoute === 'orders'} onclick={() => (previewRoute = 'orders')}>Orders ({demoOrders.length})</button>
							</div>
						</div>

						{#if previewRoute === 'register'}
							<div class="demo-pos">
								<div class="demo-menu">
									<span class="demo-label">Tap to add item</span>
									<div class="demo-grid">
										{#each [
											{ name: 'Es Kopi Susu Gula Aren', price: 24000, tag: 'Best seller' },
											{ name: 'Matcha Oat Latte', price: 32000, tag: 'Iced' },
											{ name: 'Croissant Butter', price: 28000, tag: 'Warm' },
											{ name: 'Americano Arabica', price: 20000, tag: 'Hot / Iced' },
										] as drink (drink.name)}
											<button type="button" class="drink-tile" onclick={() => addDrink(drink.name, drink.price)}>
												<span class="drink-tag">{drink.tag}</span>
												<span class="drink-name">{drink.name}</span>
												<span class="drink-price">{formatIdr(drink.price)}</span>
											</button>
										{/each}
									</div>
								</div>

								<div class="demo-cart">
									<div class="cart-head">
										<span>Current ticket</span>
										<span>{cart.reduce((s, i) => s + i.qty, 0)} items</span>
									</div>
									<div class="cart-items">
										{#if cart.length === 0}
											<p class="cart-empty">Tap any drink to start an order.</p>
										{:else}
											{#each cart as item (item.name)}
												<div class="cart-row">
													<span>{item.qty}× {item.name}</span>
													<span>{formatIdr(item.price * item.qty)}</span>
												</div>
											{/each}
										{/if}
									</div>
									<div class="cart-total">
										<span>Total (0% MDR)</span>
										<strong>{formatIdr(cartTotal)}</strong>
									</div>
									<button type="button" class="qris-pay-btn" disabled={cartTotal === 0} onclick={completeQrisSale}>
										Pay with QRIS · {formatIdr(cartTotal)}
									</button>
								</div>
							</div>
						{:else}
							<div class="demo-orders">
								<div class="orders-list">
									{#each demoOrders as order (order.id)}
										<button
											type="button"
											class="order-row"
											data-active={activeReceiptId === order.id}
											onclick={() => (activeReceiptId = order.id)}
										>
											<div>
												<div class="order-id">{order.id} · {order.customer}</div>
												<div class="order-meta">{order.method} · {order.time}</div>
											</div>
											<div class="order-right">
												<span class="order-amt">{formatIdr(order.total)}</span>
												<span class="order-st" data-void={order.status === 'Void'}>{order.status}</span>
											</div>
										</button>
									{/each}
								</div>

								{#if activeReceipt}
									<div class="paper-receipt">
										<div class="rcp-head">
											<Icon icon={Receipt} size={15} />
											<strong>Warung Kopi Bu Siti</strong>
											<span>Order {activeReceipt.id}</span>
										</div>
										<div class="rcp-line"><span>Method</span><span>{activeReceipt.method}</span></div>
										<div class="rcp-line"><span>Total</span><strong>{formatIdr(activeReceipt.total)}</strong></div>
										<div class="rcp-line"><span>Status</span><span>{activeReceipt.status}</span></div>
										<div class="rcp-actions">
											<button type="button" class="rcp-btn" onclick={() => store.toast('Receipt sent to printer', activeReceipt.id, 'info')}>Print receipt</button>
											{#if activeReceipt.status !== 'Void'}
												<button type="button" class="rcp-void" onclick={() => voidOrder(activeReceipt.id)}>Void order</button>
											{/if}
										</div>
									</div>
								{/if}
							</div>
						{/if}
					</div>
				{/key}
				{/if}
			</div>
		{:else if store.activeAppTool === 'code'}
			<div class="code-stage">
				<aside class="file-tree">
					<span class="tree-head">Files</span>
					{#each app.files as file, idx (file.path)}
						<button
							type="button"
							class="tree-item"
							data-active={selectedFileIdx === idx}
							onclick={() => (selectedFileIdx = idx)}
						>
							<Icon icon={FileCode} size={13} />
							<span>{file.path.split('/').pop()}</span>
						</button>
					{/each}
				</aside>
				{#if currentFile}
					<div class="code-view" data-nv-scroll>
						<div class="code-bar">
							<span class="code-path">{currentFile.path}</span>
							<button
								type="button"
								class="ask-koda-btn"
								onclick={() => {
									store.quotedFile = currentFile.path;
									store.toast('File quoted in Build Chat', currentFile.path, 'info');
								}}
							>
								<span>Ask Koda about this file</span>
							</button>
						</div>
						<pre class="code-pre">{#each currentFile.lines as line, i (i)}<div class="code-line"><span class="ln">{i + 1}</span><span>{line}</span></div>{/each}</pre>
					</div>
				{/if}
			</div>
		{:else if store.activeAppTool === 'design'}
			<div class="tool-panel" data-nv-scroll>
				<div class="panel-header">
					<div class="panel-title-row">
						<Mascot agent="sora" size={20} live={false} />
						<div>
							<h2>Design Artboards</h2>
							<p>Generated and synced with Sora before code implementation.</p>
						</div>
					</div>
					<button
						type="button"
						class="top-btn"
						onclick={() => {
							buildDraft = 'Sora, buat varian tampilan menu pagi dengan foto besar dan tombol order cepat.';
							store.toast('Prompt added to Build Chat', undefined, 'info');
						}}
					>
						<span>Request variant</span>
					</button>
				</div>
				<div class="artboard-grid">
					{#each ['Storefront · Mobile 390px', 'POS Register · Tablet', 'Digital Receipt & Void'] as board (board)}
						<div class="artboard-card">
							<div class="artboard-preview" data-nv-aura-backdrop>
								<span class="artboard-tag">Approved</span>
							</div>
							<div class="artboard-foot">
								<span>{board}</span>
								<Icon icon={Check} size={14} />
							</div>
						</div>
					{/each}
				</div>
			</div>
		{:else if store.activeAppTool === 'database'}
			<div class="tool-panel" data-nv-scroll>
				<div class="panel-header">
					<div>
						<h2>PostgreSQL Database</h2>
						<p>Pre-provisioned for {app.name}. Export full SQL dump anytime.</p>
					</div>
					<div class="panel-actions">
						<div class="env-switch">
							<button type="button" data-active={dbEnv === 'dev'} onclick={() => (dbEnv = 'dev')}>Development</button>
							<button type="button" data-active={dbEnv === 'prod'} onclick={() => (dbEnv = 'prod')}>Production</button>
						</div>
						<button type="button" class="top-btn" onclick={() => store.toast('SQL dump downloaded', `${app.name}-${dbEnv}.sql`)}>
							<Icon icon={Download} size={13} />
							<span>SQL dump</span>
						</button>
					</div>
				</div>

				{#if app.tables.length > 0 && currentTable}
					<div class="table-chips">
						{#each app.tables as tbl, idx (tbl.name)}
							<button
								type="button"
								class="tbl-chip"
								data-active={selectedTableIdx === idx}
								onclick={() => (selectedTableIdx = idx)}
							>
								<span>{tbl.name}</span>
								<span class="tbl-cnt">{tbl.rowsCount}</span>
							</button>
						{/each}
					</div>
					<div class="grid-box">
						<table class="db-table">
							<thead>
								<tr>
									{#each currentTable.columns as col (col)}
										<th>{col}</th>
									{/each}
								</tr>
							</thead>
							<tbody>
								{#each currentTable.rows as row, rIdx (rIdx)}
									<tr>
										{#each row as cell, cIdx (cIdx)}
											<td>{cell}</td>
										{/each}
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{:else}
					<p class="empty-note">This project does not use a database yet. Ask Koda to add one anytime.</p>
				{/if}
			</div>
		{:else if store.activeAppTool === 'deployments'}
			<div class="tool-panel" data-nv-scroll>
				<div class="panel-header">
					<div>
						<h2>Deployments & Versions</h2>
						<p>Every milestone is immutable and reversible with one click.</p>
					</div>
					<button type="button" class="publish-cta" onclick={() => (store.publishOpen = true)}>
						<Icon icon={Rocket} size={13} />
						<span>Publish latest</span>
					</button>
				</div>
				<div class="deploy-list">
					{#each app.milestones as ms (ms.id)}
						<div class="deploy-row">
							<span class="deploy-ver">{ms.version}</span>
							<div class="deploy-copy">
								<span class="deploy-title">{ms.title}</span>
								<span class="deploy-sub">{ms.summary} · {ms.time} · built in {ms.duration}</span>
							</div>
							{#if ms.current}
								<span class="live-pill">Current</span>
							{:else}
								<button type="button" class="top-btn" onclick={() => store.restoreMilestone(ms.id)}>
									<Icon icon={RotateCcw} size={13} />
									<span>Roll back</span>
								</button>
							{/if}
						</div>
					{/each}
				</div>
			</div>
		{:else if store.activeAppTool === 'issues'}
			<div class="tool-panel" data-nv-scroll>
				<div class="panel-header">
					<div>
						<h2>Issues & Next Milestones</h2>
						<p>Send any item directly to Koda to implement.</p>
					</div>
				</div>
				<div class="kanban">
					{#each [
						{ key: 'todo', label: 'To do' },
						{ key: 'in_progress', label: 'In progress' },
						{ key: 'done', label: 'Done' },
					] as col (col.key)}
						<div class="kanban-col">
							<span class="kanban-head">{col.label}</span>
							{#each app.issues.filter((i) => i.status === col.key) as issue (issue.id)}
								<div class="issue-card">
									<div class="issue-top">
										<span class="issue-id">{issue.id}</span>
										<span class="issue-tag">{issue.tag}</span>
									</div>
									<p class="issue-title">{issue.title}</p>
									{#if issue.status !== 'done'}
										<button
											type="button"
											class="issue-ask"
											onclick={() => {
												buildDraft = issue.prompt;
												store.toast('Loaded into Build Chat', issue.id, 'info');
											}}
										>
											<span>Ask Koda to build</span>
											<Icon icon={ArrowUpRight} size={12} />
										</button>
									{/if}
								</div>
							{/each}
						</div>
					{/each}
				</div>
			</div>
		{:else if store.activeAppTool === 'monitor'}
			<div class="tool-panel" data-nv-scroll>
				<div class="panel-header">
					<div>
						<h2>Monitor</h2>
						<p>Live requests and runtime health for {app.url}.</p>
					</div>
					<div class="env-switch">
						{#each ['1h', '24h', '7d'] as r (r)}
							<button type="button" data-active={monitorRange === r} onclick={() => (monitorRange = r as '1h' | '24h' | '7d')}>{r}</button>
						{/each}
					</div>
				</div>
				<div class="stat-row">
					<div class="stat-card"><span>Requests ({monitorRange})</span><strong>352</strong></div>
					<div class="stat-card"><span>Success rate</span><strong>99.7%</strong></div>
					<div class="stat-card"><span>Median latency</span><strong>34 ms</strong></div>
				</div>
				<div class="bars-card">
					{#each app.traffic as bar (bar.label)}
						<div class="bar-col">
							<div class="bar-track"><span class="bar-fill" style:height="{bar.value}%"></span></div>
							<span class="bar-label">{bar.label}</span>
						</div>
					{/each}
				</div>
			</div>
		{:else}
			<div class="tool-panel" data-nv-scroll>
				<div class="panel-header">
					<div>
						<h2>
							{store.activeAppTool === 'domain'
								? 'Domain & Routing'
								: store.activeAppTool === 'team'
									? 'Team & Access'
									: store.activeAppTool === 'secrets'
										? 'Environment Secrets'
										: 'App Settings'}
						</h2>
						<p>Manage {app.name} directly without leaving your workspace.</p>
					</div>
				</div>
				{#if store.activeAppTool === 'domain'}
					<div class="deploy-list">
						<div class="deploy-row">
							<Icon icon={Globe} size={16} />
							<div class="deploy-copy">
								<span class="deploy-title">https://{app.url}</span>
								<span class="deploy-sub">Default Nomi HTTPS subdomain · TLS active</span>
							</div>
							<span class="live-pill">Active</span>
						</div>
					</div>
				{:else if store.activeAppTool === 'team'}
					<div class="deploy-list">
						{#each app.members as person (person.email)}
							<div class="deploy-row">
								<div class="deploy-copy">
									<span class="deploy-title">{person.name}</span>
									<span class="deploy-sub">{person.email}</span>
								</div>
								<span class="live-pill">{person.role}</span>
							</div>
						{/each}
					</div>
				{:else if store.activeAppTool === 'secrets'}
					<div class="deploy-list">
						{#each app.secrets as secret (secret.name)}
							<div class="deploy-row">
								<div class="deploy-copy">
									<span class="deploy-title">{secret.name}</span>
									<span class="deploy-sub">Updated {secret.updated} by {secret.by}</span>
								</div>
								<span class="deploy-ver">••••••</span>
							</div>
						{/each}
					</div>
				{:else}
					<div class="deploy-list">
						<div class="deploy-row">
							<div class="deploy-copy">
								<span class="deploy-title">Export full repository</span>
								<span class="deploy-sub">Download complete source code, Dockerfile, and database dump.</span>
							</div>
							<button type="button" class="top-btn" onclick={() => (store.exportOpen = true)}>
								<Icon icon={Download} size={13} />
								<span>Export ZIP</span>
							</button>
						</div>
						<div class="deploy-row">
							<div class="deploy-copy">
								<span class="deploy-title">Workspace</span>
								<span class="deploy-sub">{app.workspace} · Owned by Budi Santoso</span>
							</div>
							<button type="button" class="top-btn" onclick={() => store.openAppsList()}>All apps</button>
						</div>
					</div>
				{/if}
			</div>
		{/if}

		{#if !store.demo}
		<div class="console-dock" data-open={store.consoleOpen}>
			<button type="button" class="console-bar" onclick={() => (store.consoleOpen = !store.consoleOpen)}>
				<span class="console-left">
					<Icon icon={SquareTerminal} size={13} />
					<span>Console</span>
					<span class="console-ok">0 errors</span>
				</span>
				<Icon icon={store.consoleOpen ? ChevronDown : ChevronUp} size={13} />
			</button>
			{#if store.consoleOpen}
				<div class="console-body" data-nv-scroll>
					{#each app.consoleLines as line, idx (idx)}
						<div class="console-line" data-level={line.level}>
							<span class="c-time">{line.time}</span>
							<span>{line.text}</span>
						</div>
					{/each}
				</div>
			{/if}
		</div>
		{/if}
	</section>

	{#if store.mobileToolsOpen}
		<div class="m-sheet-backdrop" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && (store.mobileToolsOpen = false)}>
			<div class="m-sheet" role="dialog" aria-modal="true" aria-label="App workspace tools">
				<span class="m-sheet-grab" aria-hidden="true"></span>
				<div class="m-sheet-head">
					<span class="m-sheet-title">{app.name} · {app.version}</span>
					<button type="button" class="icon-mini" aria-label="Close tools" onclick={() => (store.mobileToolsOpen = false)}>
						<Icon icon={X} size={15} />
					</button>
				</div>
				<div class="m-tools-grid">
					{#each MOBILE_TOOLS as tool (tool.id)}
						<button
							type="button"
							class="m-tool-tile"
							data-active={store.activeAppTool === tool.id}
							onclick={() => {
								store.activeAppTool = tool.id;
								store.mobileBuildPane = 'stage';
								store.mobileToolsOpen = false;
							}}
						>
							<Icon icon={tool.icon} size={16} />
							<span>{tool.label}</span>
						</button>
					{/each}
				</div>
				<div class="m-sheet-foot">
					<button
						type="button"
						class="m-sheet-action"
						onclick={() => {
							store.mobileToolsOpen = false;
							store.exportOpen = true;
						}}
					>
						<Icon icon={Download} size={14} />
						<span>Export repo</span>
					</button>
					<button
						type="button"
						class="m-sheet-action"
						onclick={() => {
							store.mobileToolsOpen = false;
							store.toast('Share link copied', `https://${app.url}`, 'info');
						}}
					>
						<Icon icon={Share2} size={14} />
						<span>Share URL</span>
					</button>
				</div>
			</div>
		</div>
	{/if}
</div>

<style>
	.build-shell {
		display: flex;
		min-height: 0;
		flex: 1;
		overflow: hidden;
	}

	.build-shell[data-resizing='true'] {
		user-select: none;
		cursor: col-resize;
	}

	.builder-col {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		background: var(--nv-bg);
	}

	.resize-rail {
		position: relative;
		display: flex;
		width: 8px;
		flex-shrink: 0;
		cursor: col-resize;
		align-items: center;
		justify-content: center;
		border: 0;
		padding: 0;
		background: transparent;
		margin: 0 -3px;
		z-index: 15;
		outline: none;
	}

	.resize-bar {
		width: 1px;
		height: 100%;
		background: var(--nv-border);
		transition: width 120ms ease, background 120ms ease;
	}

	.resize-rail:hover .resize-bar,
	.resize-rail:focus-visible .resize-bar,
	.resize-rail[data-active='true'] .resize-bar {
		width: 3px;
		background: var(--nv-accent);
	}

	.builder-head {
		display: flex;
		height: var(--nv-topbar-h);
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		padding: 0 14px;
		border-bottom: 1px solid var(--nv-border);
	}

	.builder-who {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
	}

	.builder-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13.5px;
		font-weight: 600;
	}

	.builder-ver {
		padding: 1px 6px;
		border-radius: 6px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-weight: 600;
	}

	.icon-mini {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.icon-mini:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.builder-stream {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 16px;
		overflow-y: auto;
		padding: 16px 14px;
	}

	.b-user {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 10px 12px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.b-user p {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.5;
	}

	.quote-tag {
		display: inline-flex;
		width: fit-content;
		align-items: center;
		gap: 5px;
		padding: 2px 7px;
		border-radius: 6px;
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-size: 11.5px;
	}

	.b-crew {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.b-crew-head {
		display: flex;
		align-items: center;
		gap: 7px;
	}

	.b-crew-name {
		font-size: 12.5px;
		font-weight: 600;
	}

	.b-crew-time {
		margin-inline-start: auto;
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.b-prose {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.55;
		color: var(--nv-text);
		white-space: pre-line;
	}

	.milestone-card {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 11px 12px;
		border-radius: 11px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.ms-top {
		display: flex;
		align-items: center;
		gap: 7px;
	}

	.ms-ver {
		padding: 1px 6px;
		border-radius: 6px;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 11px;
		font-weight: 700;
	}

	.ms-title {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12.5px;
		font-weight: 600;
	}

	.ms-current {
		font-size: 11px;
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.ms-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.ms-link {
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 11.5px;
		cursor: pointer;
	}

	.ms-link:hover {
		color: var(--nv-text);
	}

	.builder-foot {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 8px;
		padding: 10px 12px 12px;
		border-top: 1px solid var(--nv-border);
	}

	.plan-drawer {
		display: flex;
		flex-direction: column;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		overflow: hidden;
	}

	.plan-toggle {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 7px 10px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 11.5px;
		font-weight: 500;
		cursor: pointer;
	}

	.plan-items {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 0 6px 6px;
	}

	.plan-row {
		display: flex;
		align-items: center;
		gap: 7px;
		padding: 5px 6px;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12px;
		text-align: start;
		cursor: pointer;
	}

	.plan-row:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.plan-row[data-done='true'] {
		color: var(--nv-text-3);
		text-decoration: line-through;
	}

	.b-composer {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 10px 12px;
	}

	.quote-chip {
		display: inline-flex;
		width: fit-content;
		align-items: center;
		gap: 6px;
		padding: 3px 8px;
		border-radius: 7px;
		border: 1px solid var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 11.5px;
	}

	.quote-chip button {
		display: inline-flex;
		border: 0;
		background: transparent;
		color: inherit;
		cursor: pointer;
		padding: 0;
	}

	.b-input {
		width: 100%;
		resize: none;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13.5px;
		line-height: 1.45;
		outline: none;
	}

	.b-bar {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.b-spacer {
		flex: 1;
	}

	.b-send {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border-radius: 8px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		cursor: pointer;
	}

	.b-send:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	.workspace-stage {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
	}

	.stage-topbar {
		position: sticky;
		top: 0;
		z-index: 20;
		display: flex;
		height: var(--nv-topbar-h);
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 0 14px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
		backdrop-filter: blur(12px);
	}

	.stage-left,
	.stage-right {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.view-tabs {
		display: flex;
		gap: 2px;
		padding: 3px;
		border-radius: 9px;
		background: var(--nv-bg);
		border: 1px solid var(--nv-border);
	}

	.v-tab {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 26px;
		padding: 0 10px;
		border-radius: 6px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.v-tab[aria-selected='true'] {
		background: var(--nv-surface);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.device-group {
		display: flex;
		gap: 2px;
	}

	.dev-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border-radius: 7px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.dev-btn[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
	}

	.ver-wrap {
		position: relative;
	}

	.top-icon-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		cursor: pointer;
	}

	.top-icon-btn:hover {
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
	}

	.ver-btn,
	.top-btn {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 30px;
		padding: 0 10px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.ver-btn:hover,
	.top-btn:hover {
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
	}

	.ver-menu {
		position: absolute;
		top: calc(100% + 6px);
		right: 0;
		z-index: 30;
		display: flex;
		width: 260px;
		flex-direction: column;
		gap: 2px;
		padding: 6px;
		border-radius: 10px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
	}

	.ver-opt {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 7px 8px;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12px;
		cursor: pointer;
		text-align: start;
	}

	.ver-opt:hover,
	.ver-opt[data-active='true'] {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.ver-tag {
		font-weight: 700;
		color: var(--nv-accent-text);
	}

	.ver-title {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.publish-cta {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 30px;
		padding: 0 12px;
		border-radius: 8px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
	}

	.pub-count {
		padding: 0 5px;
		border-radius: 999px;
		background: oklch(0 0 0 / 0.18);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.browser-bar {
		position: sticky;
		top: var(--nv-topbar-h);
		z-index: 18;
		display: flex;
		height: 40px;
		flex-shrink: 0;
		align-items: center;
		gap: 10px;
		padding: 0 14px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-bg) 90%, transparent);
		backdrop-filter: blur(10px);
	}

	.url-pill {
		display: flex;
		flex: 1;
		min-width: 0;
		height: 28px;
		align-items: center;
		justify-content: space-between;
		padding: 0 10px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.url-route {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.url-open {
		display: inline-flex;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.sandbox-status {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: 11.5px;
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.sb-dot {
		width: 7px;
		height: 7px;
		border-radius: 999px;
		background: var(--nv-accent);
	}

	.preview-canvas {
		display: flex;
		min-height: 0;
		flex: 1;
		justify-content: center;
		overflow-y: auto;
		padding: 20px;
	}

	.live-app-frame {
		display: flex;
		width: 100%;
		max-width: 820px;
		height: fit-content;
		flex-direction: column;
		overflow: hidden;
		border-radius: 14px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-float);
	}

	.demo-frame {
		height: 100%;
		min-height: 560px;
	}

	.demo-frame iframe {
		flex: 1;
		width: 100%;
		min-height: 560px;
		border: 0;
		background: white;
	}

	.demo-empty {
		display: flex;
		max-width: 320px;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		margin: auto;
		color: var(--nv-text-2);
		font-size: 14px;
		line-height: 1.5;
		text-align: center;
	}

	.demo-quota {
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--nv-text-3);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
	}

	.demo-track {
		position: relative;
		width: 56px;
		height: 5px;
		flex-shrink: 0;
		overflow: hidden;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
	}

	.demo-fill {
		position: absolute;
		inset-block: 0;
		inset-inline-start: 0;
		border-radius: inherit;
		background: var(--nv-accent);
	}

	.publish-cta:disabled,
	.m-publish-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.demo-model {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 4px 10px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
	}

	.demo-waitlist {
		display: inline-flex;
		min-height: 40px;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-md);
		background: var(--nv-text);
		color: var(--nv-bg);
		font-size: 14px;
		font-weight: 600;
		text-decoration: none;
	}

	.live-app-frame[data-device='phone'] {
		max-width: 390px;
		border-radius: 26px;
	}

	.demo-nav {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 14px 16px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.demo-brand {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.demo-logo {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		border-radius: 9px;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 12px;
		font-weight: 700;
	}

	.demo-title {
		font-size: 14px;
		font-weight: 600;
	}

	.demo-sub {
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.demo-tabs {
		display: flex;
		gap: 4px;
	}

	.demo-tabs button {
		height: 28px;
		padding: 0 11px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.demo-tabs button[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
	}

	.demo-pos {
		display: grid;
		grid-template-columns: 1.35fr 1fr;
		gap: 16px;
		padding: 16px;
	}

	.live-app-frame[data-device='phone'] .demo-pos,
	.live-app-frame[data-device='phone'] .demo-orders {
		grid-template-columns: 1fr;
	}

	.demo-menu {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.demo-label {
		font-size: 11.5px;
		font-weight: 600;
		color: var(--nv-text-3);
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}

	.demo-grid {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 8px;
	}

	.drink-tile {
		display: flex;
		flex-direction: column;
		gap: 5px;
		padding: 11px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
	}

	.drink-tile:hover {
		border-color: var(--nv-accent);
	}

	.drink-tag {
		font-size: 10.5px;
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.drink-name {
		font-size: 12.5px;
		font-weight: 600;
		line-height: 1.35;
	}

	.drink-price {
		margin-top: auto;
		font-size: 12px;
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}

	.demo-cart {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 13px;
		border-radius: 11px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.cart-head,
	.cart-row,
	.cart-total {
		display: flex;
		align-items: center;
		justify-content: space-between;
		font-size: 12.5px;
		font-variant-numeric: tabular-nums;
	}

	.cart-row {
		gap: 8px;
	}

	.cart-row span:last-child {
		white-space: nowrap;
		flex-shrink: 0;
	}

	.cart-head {
		font-weight: 600;
		color: var(--nv-text-2);
	}

	.cart-items {
		display: flex;
		min-height: 76px;
		flex-direction: column;
		gap: 7px;
	}

	.cart-empty {
		margin: 0;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.cart-total {
		padding-top: 8px;
		border-top: 1px solid var(--nv-border);
	}

	.qris-pay-btn {
		height: 36px;
		border-radius: 9px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
	}

	.qris-pay-btn:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	.demo-orders {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 14px;
		padding: 16px;
	}

	.orders-list {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.order-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 10px 12px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
	}

	.order-row[data-active='true'] {
		border-color: var(--nv-accent);
	}

	.order-id {
		font-size: 13px;
		font-weight: 600;
	}

	.order-meta {
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.order-right {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 2px;
	}

	.order-amt {
		font-size: 12.5px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.order-st {
		font-size: 11px;
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.order-st[data-void='true'] {
		color: var(--nv-danger);
	}

	.paper-receipt {
		display: flex;
		flex-direction: column;
		gap: 9px;
		padding: 14px;
		border-radius: 11px;
		border: 1px dashed var(--nv-border-strong);
		background: var(--nv-bg);
	}

	.rcp-head {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 2px;
		padding-bottom: 8px;
		border-bottom: 1px dashed var(--nv-border);
		font-size: 12.5px;
	}

	.rcp-line {
		display: flex;
		justify-content: space-between;
		font-size: 12.5px;
		font-variant-numeric: tabular-nums;
	}

	.rcp-actions {
		display: flex;
		gap: 6px;
		padding-top: 6px;
	}

	.rcp-btn,
	.rcp-void {
		flex: 1;
		height: 30px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 12px;
		cursor: pointer;
	}

	.rcp-void {
		border-color: var(--nv-danger-soft);
		color: var(--nv-danger);
	}

	.code-stage {
		display: flex;
		min-height: 0;
		flex: 1;
		overflow: hidden;
	}

	.file-tree {
		display: flex;
		width: 210px;
		flex-shrink: 0;
		flex-direction: column;
		gap: 3px;
		padding: 12px;
		border-inline-end: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.tree-head {
		padding: 0 6px 6px;
		font-size: 11px;
		font-weight: 600;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.tree-item {
		display: flex;
		align-items: center;
		gap: 7px;
		padding: 7px 8px;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		cursor: pointer;
		text-align: start;
	}

	.tree-item[data-active='true'] {
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 500;
	}

	.code-view {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow: auto;
	}

	.code-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 10px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.code-path {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12.5px;
		color: var(--nv-text-2);
	}

	.ask-koda-btn {
		height: 28px;
		padding: 0 10px;
		border-radius: 8px;
		border: 1px solid var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 12px;
		font-weight: 600;
		cursor: pointer;
	}

	.code-pre {
		margin: 0;
		padding: 16px;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12.5px;
		line-height: 1.7;
		color: var(--nv-text);
	}

	.code-line {
		display: flex;
		gap: 16px;
	}

	.ln {
		width: 24px;
		text-align: end;
		color: var(--nv-text-3);
		user-select: none;
	}

	.tool-panel {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 18px;
		overflow-y: auto;
		padding: 22px 24px;
	}

	.panel-header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.panel-title-row {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.panel-header h2 {
		margin: 0;
		font-size: 17px;
		font-weight: 600;
	}

	.panel-header p {
		margin: 2px 0 0;
		font-size: 13px;
		color: var(--nv-text-2);
	}

	.panel-actions {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.env-switch {
		display: flex;
		gap: 2px;
		padding: 3px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.env-switch button {
		height: 24px;
		padding: 0 9px;
		border-radius: 6px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12px;
		cursor: pointer;
	}

	.env-switch button[data-active='true'] {
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 500;
	}

	.artboard-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 14px;
	}

	.artboard-card {
		overflow: hidden;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.artboard-preview {
		display: flex;
		height: 150px;
		align-items: flex-end;
		padding: 10px;
	}

	.artboard-tag {
		padding: 2px 8px;
		border-radius: 999px;
		background: var(--nv-surface);
		font-size: 11px;
		font-weight: 600;
	}

	.artboard-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 10px 12px;
		font-size: 12.5px;
		font-weight: 500;
	}

	.table-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.tbl-chip {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		height: 32px;
		padding: 0 11px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		cursor: pointer;
	}

	.tbl-chip[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.tbl-cnt {
		font-size: 11px;
		opacity: 0.8;
		font-variant-numeric: tabular-nums;
	}

	.grid-box {
		overflow-x: auto;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.db-table {
		width: 100%;
		border-collapse: collapse;
		font-size: 12.5px;
		font-variant-numeric: tabular-nums;
	}

	.db-table th,
	.db-table td {
		padding: 10px 14px;
		text-align: start;
		border-bottom: 1px solid var(--nv-border);
	}

	.db-table th {
		font-size: 11px;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.db-table tr:last-child td {
		border-bottom: 0;
	}

	.deploy-list {
		display: flex;
		flex-direction: column;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.deploy-row {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 13px 15px;
		border-bottom: 1px solid var(--nv-border);
	}

	.deploy-row:last-child {
		border-bottom: 0;
	}

	.deploy-ver {
		padding: 2px 8px;
		border-radius: 7px;
		background: var(--nv-surface-2);
		font-size: 12px;
		font-weight: 700;
	}

	.deploy-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.deploy-title {
		font-size: 13.5px;
		font-weight: 600;
	}

	.deploy-sub {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.live-pill {
		padding: 3px 9px;
		border-radius: 999px;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 11.5px;
		font-weight: 600;
	}

	.kanban {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 12px;
	}

	.kanban-col {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 10px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.kanban-head {
		font-size: 11.5px;
		font-weight: 600;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.issue-card {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 11px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.issue-top {
		display: flex;
		justify-content: space-between;
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.issue-id {
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.issue-tag {
		padding: 1px 6px;
		border-radius: 999px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
	}

	.issue-title {
		margin: 0;
		font-size: 13px;
		font-weight: 500;
		line-height: 1.4;
	}

	.issue-ask {
		display: inline-flex;
		width: fit-content;
		align-items: center;
		gap: 5px;
		border: 0;
		background: transparent;
		color: var(--nv-accent-text);
		font-size: 12px;
		font-weight: 600;
		cursor: pointer;
		padding: 0;
	}

	.stat-row {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 12px;
	}

	.stat-card {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.stat-card span {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.stat-card strong {
		font-size: 22px;
		font-variant-numeric: tabular-nums;
	}

	.bars-card {
		display: grid;
		height: 180px;
		grid-template-columns: repeat(6, 1fr);
		gap: 14px;
		padding: 18px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.bar-col {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
	}

	.bar-track {
		display: flex;
		width: 100%;
		max-width: 42px;
		flex: 1;
		align-items: flex-end;
		border-radius: 7px;
		background: var(--nv-surface-2);
		overflow: hidden;
	}

	.bar-fill {
		width: 100%;
		border-radius: 7px;
		background: var(--nv-accent);
	}

	.bar-label {
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.empty-note {
		margin: 0;
		font-size: 13px;
		color: var(--nv-text-3);
	}

	.console-dock {
		flex-shrink: 0;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.console-bar {
		display: flex;
		width: 100%;
		height: 34px;
		align-items: center;
		justify-content: space-between;
		padding: 0 14px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12px;
		cursor: pointer;
	}

	.console-left {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.console-ok {
		color: var(--nv-accent-text);
		font-weight: 500;
	}

	.console-body {
		max-height: 140px;
		overflow-y: auto;
		padding: 6px 14px 12px;
		border-top: 1px solid var(--nv-border);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12px;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.console-line {
		display: flex;
		gap: 10px;
		color: var(--nv-text-2);
	}

	.console-line[data-level='ok'] {
		color: var(--nv-accent-text);
	}

	.c-time {
		color: var(--nv-text-3);
	}

	.m-build-bar {
		display: none;
	}

	@media (max-width: 1024px) {
		.builder-col {
			width: 320px;
		}
	}

	@media (max-width: 768px) {
		.build-shell {
			flex-direction: column;
			height: 100%;
			overflow: hidden;
		}

		.m-build-bar {
			display: flex;
			flex-direction: column;
			gap: 8px;
			flex-shrink: 0;
			padding: 8px 12px 10px;
			border-bottom: 1px solid var(--nv-border);
			background: color-mix(in oklab, var(--nv-bg) 92%, transparent);
			backdrop-filter: blur(12px);
		}

		.m-build-top {
			display: flex;
			align-items: center;
			justify-content: space-between;
			gap: 8px;
		}

		.m-build-id {
			display: flex;
			min-width: 0;
			align-items: center;
			gap: 8px;
		}

		.m-back {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			width: 40px;
			height: 40px;
			margin-inline-start: -6px;
			border-radius: 9px;
			border: 0;
			background: transparent;
			color: var(--nv-text-2);
			cursor: pointer;
			flex-shrink: 0;
		}

		.m-app-name {
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
			font-size: 14px;
			font-weight: 600;
		}

		.m-build-actions {
			display: flex;
			align-items: center;
			gap: 6px;
			flex-shrink: 0;
		}

		.m-tool-trigger {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			width: 38px;
			height: 38px;
			border-radius: 9px;
			border: 1px solid var(--nv-border);
			background: var(--nv-surface);
			color: var(--nv-text-2);
			cursor: pointer;
		}

		.m-publish-btn {
			display: inline-flex;
			align-items: center;
			gap: 5px;
			height: 38px;
			padding: 0 12px;
			border-radius: 9px;
			border: 0;
			background: var(--nv-accent);
			color: var(--nv-accent-ink);
			font-size: 12.5px;
			font-weight: 600;
			cursor: pointer;
		}

		.m-pub-count {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			min-width: 16px;
			height: 16px;
			padding: 0 4px;
			border-radius: 999px;
			background: oklch(0 0 0 / 0.18);
			font-size: 10.5px;
			font-weight: 700;
			font-variant-numeric: tabular-nums;
		}

		.m-build-seg-row {
			display: flex;
			align-items: center;
			gap: 8px;
		}

		.m-seg {
			display: grid;
			flex: 1;
			grid-template-columns: 1fr 1fr;
			gap: 3px;
			padding: 3px;
			border-radius: 10px;
			border: 1px solid var(--nv-border);
			background: var(--nv-rail);
		}

		.m-seg-btn {
			min-height: 34px;
			border-radius: 7px;
			border: 1px solid transparent;
			background: transparent;
			color: var(--nv-text-3);
			font-size: 12.5px;
			font-weight: 500;
			cursor: pointer;
		}

		.m-seg-btn[aria-selected='true'] {
			border-color: var(--nv-border);
			background: var(--nv-surface);
			color: var(--nv-text);
			font-weight: 600;
			box-shadow: var(--nv-specular);
		}

		.m-console-btn {
			position: relative;
			display: inline-flex;
			align-items: center;
			justify-content: center;
			width: 38px;
			height: 38px;
			border-radius: 9px;
			border: 1px solid var(--nv-border);
			background: var(--nv-surface);
			color: var(--nv-text-2);
			cursor: pointer;
			flex-shrink: 0;
		}

		.m-console-btn[data-open='true'] {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}

		.m-console-dot {
			position: absolute;
			top: 6px;
			right: 6px;
			width: 6px;
			height: 6px;
			border-radius: 999px;
			background: var(--nv-accent);
		}

		.resize-rail,
		.builder-head,
		.stage-topbar {
			display: none;
		}

		.builder-col {
			width: 100% !important;
			flex: 1;
			min-height: 0;
			overflow: hidden;
			border-inline-end: 0;
		}

		.workspace-stage {
			flex: 1;
			min-height: 0;
			overflow: hidden;
		}

		.browser-bar {
			top: 0;
		}

		.build-shell[data-mobile-pane='chat'] .workspace-stage {
			display: none;
		}

		.build-shell[data-mobile-pane='stage'] .builder-col {
			display: none;
		}

		.builder-foot {
			padding: 8px 12px max(10px, env(safe-area-inset-bottom, 0px));
		}

		.b-input {
			font-size: 16px;
		}

		.preview-canvas {
			padding: 10px;
		}

		.live-app-frame {
			max-width: 100%;
			border-radius: 12px;
		}

		.b-send {
			width: 38px;
			height: 38px;
		}

		.demo-pos,
		.demo-orders,
		.kanban,
		.stat-row {
			grid-template-columns: 1fr;
		}

		.sandbox-status span:last-child {
			display: none;
		}

		@media (max-width: 360px) {
			.demo-grid {
				grid-template-columns: 1fr;
			}
		}

		.m-sheet-backdrop {
			position: fixed;
			inset: 0;
			z-index: 80;
			display: flex;
			align-items: flex-end;
			background: oklch(0 0 0 / 0.5);
			backdrop-filter: blur(5px);
		}

		.m-sheet {
			display: flex;
			width: 100%;
			flex-direction: column;
			gap: 14px;
			padding: 10px 16px max(18px, env(safe-area-inset-bottom, 0px));
			border-radius: 20px 20px 0 0;
			border-top: 1px solid var(--nv-border-strong);
			background: var(--nv-elevated);
			box-shadow: var(--nv-shadow-float);
		}

		.m-sheet-grab {
			width: 36px;
			height: 4px;
			margin: 0 auto;
			border-radius: 999px;
			background: var(--nv-border-strong);
		}

		.m-sheet-head {
			display: flex;
			align-items: center;
			justify-content: space-between;
		}

		.m-sheet-title {
			font-size: 14px;
			font-weight: 600;
		}

		.m-tools-grid {
			display: grid;
			grid-template-columns: repeat(3, minmax(0, 1fr));
			gap: 8px;
		}

		.m-tool-tile {
			display: flex;
			flex-direction: column;
			align-items: center;
			justify-content: center;
			gap: 6px;
			min-height: 62px;
			padding: 10px 6px;
			border-radius: 12px;
			border: 1px solid var(--nv-border);
			background: var(--nv-surface);
			color: var(--nv-text-2);
			font-size: 12px;
			font-weight: 500;
			cursor: pointer;
		}

		.m-tool-tile[data-active='true'] {
			border-color: var(--nv-accent);
			background: var(--nv-accent-soft);
			color: var(--nv-accent-text);
			font-weight: 600;
		}

		.m-sheet-foot {
			display: grid;
			grid-template-columns: 1fr 1fr;
			gap: 8px;
		}

		.m-sheet-action {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			gap: 6px;
			height: 38px;
			border-radius: 10px;
			border: 1px solid var(--nv-border);
			background: var(--nv-bg);
			color: var(--nv-text);
			font-size: 12.5px;
			font-weight: 500;
			cursor: pointer;
		}
	}
</style>
