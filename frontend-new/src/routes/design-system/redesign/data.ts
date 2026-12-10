import type { CrewId } from '$lib/ds/agents/crew';

export type VariantId = 'harness' | 'studio' | 'crew';
export type ScreenId = 'home' | 'chat' | 'build';
export type ThemeMode = 'dark' | 'light';

export type ThreadItem = {
	id: string;
	workspace: string;
	title: string;
	preview: string;
	time: string;
	agent: CrewId;
	active?: boolean;
	live?: boolean;
};

export type ContextChip = {
	id: string;
	label: string;
	meta?: string;
	kind: 'code' | 'image' | 'branch';
};

export type ReasoningStep = {
	title: string;
	detail: string;
};

export type BuildNode = {
	id: string;
	group: string;
	groupTone: 'orchid' | 'mint' | 'sky' | 'honey';
	title: string;
	subtitle: string;
	description: string;
	stat: string;
	duration: string;
	status: 'done' | 'attention' | 'skipped';
};

export type LogRow = {
	row: number;
	item: string;
	price: string;
	status: 'Ready' | 'Needs price';
	updated: string;
};

export const HARNESS_THREADS: ThreadItem[] = [
	{
		id: 'warung-checkout',
		workspace: 'Nomi',
		title: 'Warung Kopi Checkout',
		preview: 'Koda: Added QRIS webhook & receipt route',
		time: '2m',
		agent: 'koda',
		active: true,
		live: true,
	},
	{
		id: 'bca-sep',
		workspace: 'Finance',
		title: 'Rekap BCA September',
		preview: 'Dana: 14 transaksi dikelompokkan',
		time: '42m',
		agent: 'dana',
	},
	{
		id: 'laundry-pickup',
		workspace: 'Nomi',
		title: 'Laundry Bu Ani Tracker',
		preview: 'Koda: Menunggu jawaban tarif kiloan',
		time: '3h',
		agent: 'koda',
	},
	{
		id: 'promo-ramadan',
		workspace: 'Design',
		title: 'Deck Promo Kopi Susu',
		preview: 'Sora: 6 slide siap ditinjau',
		time: '1d',
		agent: 'sora',
	},
];

export const CONTEXT_CHIPS: ContextChip[] = [
	{ id: 'qris', label: 'qris.ts', meta: '18–34', kind: 'code' },
	{ id: 'menu', label: 'menu-foto.png', kind: 'image' },
	{ id: 'branch', label: 'checkout-qris', kind: 'branch' },
];

export const CODE_PREVIEW = {
	file: 'qris.ts',
	path: 'src/lib/payments',
	linesRange: 'Lines 18–22 of 64',
	lines: [
		{ num: 18, code: "export async function createInvoice(order: Order) {", tone: 'plain' as const },
		{ num: 19, code: "  const amount = sumOrderItems(order.items);", tone: 'plain' as const },
		{ num: 20, code: "  if (amount < 1000) throw new Error('Min Rp 1.000');", tone: 'error' as const, badge: 'check fee' },
		{ num: 21, code: "  return gateway.qris({ amount, expiresIn: '15m' });", tone: 'plain' as const },
		{ num: 22, code: "}", tone: 'plain' as const },
	],
};

export const REASONING_SOURCES = [
	{ domain: 'qris.online', label: 'qris.online' },
	{ domain: 'bi.go.id', label: 'bi.go.id' },
	{ domain: 'svelte.dev', label: 'svelte.dev' },
];

export const REASONING_STEPS: ReasoningStep[] = [
	{
		title: 'Reading bca-sep-2026.pdf · page 4 of 12',
		detail: 'Matched 14 incoming QRIS settlements against daily coffee menu orders from Warung Kopi Bu Siti.',
	},
	{
		title: 'Checking QRIS fee & payout window',
		detail: 'Standard MDR 0.7% applies above Rp 500.000; zero fee for micro-UMKM tickets under that threshold.',
	},
	{
		title: 'Drafting checkout route & approval summary',
		detail: 'Prepared 3 files with live preview and kept the production deploy paused until you confirm.',
	},
];

export const CREW_CHANNELS: {
	group: string;
	tone: 'sky' | 'orchid' | 'mint' | 'honey';
	items: { id: string; name: string; status: string; active?: boolean; agent: CrewId }[];
}[] = [
	{
		group: 'Build',
		tone: 'mint',
		items: [
			{ id: 'warung-kopi', name: 'warung-kopi', status: 'Koda: writing menu…', active: true, agent: 'koda' },
			{ id: 'laundry-ani', name: 'laundry-ani', status: 'Koda: 3 questions', agent: 'koda' },
		],
	},
	{
		group: 'Finance',
		tone: 'honey',
		items: [
			{ id: 'kas-harian', name: 'kas-harian', status: 'Dana: Rp 1.850.000', agent: 'dana' },
			{ id: 'invoice-pt', name: 'invoice-pt', status: 'Dana: 2 overdue', agent: 'dana' },
		],
	},
	{
		group: 'Design',
		tone: 'orchid',
		items: [
			{ id: 'menu-promo', name: 'menu-promo', status: 'Sora: 6 slides ready', agent: 'sora' },
		],
	},
	{
		group: 'Daily',
		tone: 'sky',
		items: [
			{ id: 'jadwal', name: 'jadwal', status: 'Kala: 2 reminders', agent: 'kala' },
			{ id: 'riset-supplier', name: 'riset-supplier', status: 'Rena: 4 roasters', agent: 'rena' },
		],
	},
];

export const BUILD_NODES: BuildNode[] = [
	{
		id: 'menu-page',
		group: 'Storefront',
		groupTone: 'orchid',
		title: 'Menu & pre-order',
		subtitle: 'SvelteKit route',
		description: 'Mobile-first menu for Warung Kopi Bu Siti with stock badge',
		stat: '12 items',
		duration: '2.1s',
		status: 'done',
	},
	{
		id: 'qris-check',
		group: 'Checkout',
		groupTone: 'sky',
		title: 'QRIS verification',
		subtitle: 'Webhook & receipt',
		description: 'Validates payment amount and issues order number',
		stat: '2 checks',
		duration: '6ms',
		status: 'done',
	},
	{
		id: 'wa-notify',
		group: 'Fulfillment',
		groupTone: 'mint',
		title: 'WhatsApp receipt',
		subtitle: 'Customer update',
		description: 'Sends pickup time and order total to customer',
		stat: '2 sent',
		duration: '384ms',
		status: 'done',
	},
	{
		id: 'stock-alert',
		group: 'Review',
		groupTone: 'honey',
		title: 'Low-stock flag',
		subtitle: 'Needs your rule',
		description: 'Pause oat milk drinks automatically when stock hits 0',
		stat: 'Waiting',
		duration: '—',
		status: 'attention',
	},
];

export const BUILD_LOGS: LogRow[] = [
	{ row: 1, item: 'Es Kopi Susu Gula Aren (Large)', price: 'Rp 24.000', status: 'Ready', updated: '14:02' },
	{ row: 2, item: 'Matcha Oat Latte (Iced)', price: 'Rp 32.000', status: 'Ready', updated: '14:02' },
	{ row: 3, item: 'Croissant Butter Warm', price: 'Rp 28.000', status: 'Needs price', updated: '14:01' },
];

export const CREW_PULSE: { agent: CrewId; name: string; task: string; channel: string; live: boolean }[] = [
	{ agent: 'koda', name: 'Koda', task: 'Building QRIS checkout · step 3 of 6', channel: '#warung-kopi', live: true },
	{ agent: 'dana', name: 'Dana', task: 'Summarized 14 BCA transfers · Rp 1.850.000', channel: '#kas-harian', live: false },
	{ agent: 'kala', name: 'Kala', task: 'Supplier delivery reminder at 16:00', channel: '#jadwal', live: false },
	{ agent: 'sora', name: 'Sora', task: '6 menu promo slides ready to review', channel: '#menu-promo', live: false },
];

export const STUDIO_PENDING = [
	{
		id: 'q1',
		agent: 'koda' as CrewId,
		title: 'Confirm QRIS checkout deploy for Warung Kopi',
		meta: 'Rp 0 · included in Starter',
		action: 'Review deploy',
	},
	{
		id: 'q2',
		agent: 'dana' as CrewId,
		title: 'Approve 3 uncategorized supplier receipts from BCA',
		meta: 'Rp 249.000 total · 26 Jul 2026',
		action: 'Check receipts',
	},
];

export const STUDIO_RECENT = [
	{
		id: 'p1',
		initial: 'W',
		tone: 'nomi' as CrewId,
		name: 'warung-kopi-menu',
		description: 'Menu & pre-order QRIS untuk Warung Kopi Bu Siti',
		status: 'Live',
		url: 'warung-kopi.nomi.build',
		time: '2m ago',
	},
	{
		id: 'p2',
		initial: 'L',
		tone: 'tara' as CrewId,
		name: 'laundry-kiloan',
		description: 'Order & pickup tracker untuk Laundry Bu Ani',
		status: 'Needs answer',
		url: '3 questions from Koda',
		time: '48m ago',
	},
	{
		id: 'p3',
		initial: 'I',
		tone: 'dana' as CrewId,
		name: 'invoice-sinar-jaya',
		description: 'Tagihan bulanan & rekonsiliasi PT Sinar Jaya',
		status: 'Live',
		url: 'sinar-jaya.nomi.build',
		time: '2d ago',
	},
];
