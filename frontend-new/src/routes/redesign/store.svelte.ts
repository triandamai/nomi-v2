import type { CrewId } from '$lib/ds/agents/crew';
import type { ModelOption } from '$lib/ui/blocks/ModelPicker.svelte';
import type { Chip, ComposerUploads } from '$lib/chat/uploads.svelte';
import type { SearchGroup } from '$lib/search';

export type WorkspaceMode = 'agent' | 'app';
export type AgentPage = 'home' | 'crew' | 'chat' | 'apps' | 'inbox' | 'settings' | 'auth' | 'onboarding';
export type MobileBuildPane = 'chat' | 'stage';
export type AppTool =
	| 'preview'
	| 'design'
	| 'code'
	| 'database'
	| 'deployments'
	| 'issues'
	| 'monitor'
	| 'domain'
	| 'team'
	| 'secrets'
	| 'settings';
export type ThemeMode = 'dark' | 'light';
export type ProjectKind = 'web' | 'presentation' | 'video';

export type CrewProfile = {
	id: CrewId;
	name: string;
	role: string;
	specialty: string;
	status: 'idle' | 'working';
	task?: string;
};

export type ActivityItem = {
	tool: string;
	target?: string;
	detail?: string;
	duration?: string;
	kind?: 'read' | 'edit' | 'run' | 'search' | 'think' | 'check';
	added?: number;
	removed?: number;
	chips?: string[];
};

export type ChatBlock =
	| {
			kind: 'project';
			appId: string;
			name: string;
			status: string;
			url: string;
			summary: string;
	  }
	| {
			kind: 'table';
			title: string;
			columns: string[];
			rows: string[][];
	  }
	| {
			kind: 'preview';
			title: string;
			badge: string;
			headline: string;
			subline: string;
			cta: string;
			code: string;
			appId?: string;
	  };

export type ChatMessage = {
	id: string;
	sender: 'user' | 'assistant';
	agent?: CrewId;
	time: string;
	text: string;
	elapsed?: string;
	files?: string[];
	activities?: ActivityItem[];
	blocks?: ChatBlock[];
	followUps?: string[];
	feedback?: 'up' | 'down' | null;
	html?: string;
};

export type ChatThread = {
	id: string;
	title: string;
	roleTag: string;
	group: 'needs' | 'workspace' | 'crew';
	agent: CrewId;
	members?: CrewId[];
	updated: string;
	unread: number;
	needsYou?: boolean;
	linkedAppId?: string;
	preview: string;
	messages: ChatMessage[];
};

export type CommunityBuild = {
	id: string;
	name: string;
	category: 'E-commerce' | 'Business' | 'Portfolio';
	author: string;
	thumbnail: string;
	prompt: string;
};

export type BuildMilestone = {
	id: string;
	version: string;
	title: string;
	time: string;
	current?: boolean;
	summary: string;
	duration: string;
	status: 'live' | 'previous' | 'failed';
};

export type BuildTask = {
	id: string;
	label: string;
	done: boolean;
	prompt: string;
};

export type CodeFile = {
	path: string;
	folder: string;
	language: string;
	lines: string[];
};

export type DbTable = {
	name: string;
	rowsCount: number;
	columns: string[];
	rows: string[][];
};

export type AppIssue = {
	id: string;
	title: string;
	status: 'todo' | 'in_progress' | 'done';
	tag: string;
	prompt: string;
};

export type AppProject = {
	id: string;
	name: string;
	kind: ProjectKind;
	workspace: string;
	status: 'live' | 'building' | 'draft';
	agent: CrewId;
	url: string;
	version: string;
	unpublishedChanges: number;
	updated: string;
	summary: string;
	milestones: BuildMilestone[];
	nextSteps: BuildTask[];
	chat: ChatMessage[];
	files: CodeFile[];
	tables: DbTable[];
	issues: AppIssue[];
	consoleLines: { time: string; level: 'info' | 'ok' | 'warn'; text: string }[];
	traffic: { label: string; value: number }[];
	secrets: { name: string; updated: string; by: string }[];
	members: { name: string; email: string; role: 'Owner' | 'Editor' | 'Viewer'; online?: boolean }[];
	previewSrc?: string | null;
	liveUrl?: string | null;
};

export type DemoNotice = { tone: 'error' | 'offline' | 'cost'; title: string; detail?: string };

export type DemoState = {
	budget: { left: string; total: string; share: number };
	allowance: { left: string; total: string; share: number } | null;
	keepDays: number;
	starters: { label: string; prompt: string; agent: CrewId }[];
	notice: DemoNotice | null;
	locked: boolean;
	waitlist: string;
};

export type InboxEntry = {
	id: string;
	kind: 'needs' | 'reminder' | 'update';
	agent: CrewId;
	title: string;
	detail: string;
	time: string;
	read: boolean;
	done?: boolean;
	target?: { mode: WorkspaceMode; id: string; tool?: AppTool };
};

export type ToastItem = {
	id: number;
	title: string;
	detail?: string;
	tone: 'ok' | 'info';
};

export const CREW_LIST: CrewProfile[] = [
	{ id: 'nomi', name: 'Nomi', role: 'Team lead', specialty: 'Coordinates crew & plans work', status: 'idle' },
	{ id: 'koda', name: 'Koda', role: 'Builder', specialty: 'Full-stack apps, DB & deploys', status: 'working', task: 'Warung Kopi Menu' },
	{ id: 'dana', name: 'Dana', role: 'Finance', specialty: 'Receipts, invoices & cashflow', status: 'idle' },
	{ id: 'kala', name: 'Kala', role: 'Schedule', specialty: 'Reminders & recurring tasks', status: 'idle' },
	{ id: 'sora', name: 'Sora', role: 'Design', specialty: 'UI screens, brand & decks', status: 'idle' },
	{ id: 'rena', name: 'Rena', role: 'Research', specialty: 'Suppliers, pricing & checks', status: 'idle' },
];

export const MODELS: ModelOption[] = [
	{
		id: 'deepseek-v4',
		label: 'DeepSeek V4 Flash',
		group: 'nomi',
		badge: 'Fast',
		note: 'Everyday chat & rapid app iterations',
		provider: 'Nomi Credits',
	},
	{
		id: 'claude-sonnet',
		label: 'Claude Sonnet 4.5',
		group: 'nomi',
		badge: 'Best for code',
		note: 'Complex multi-file builds & UI polish',
		provider: 'Nomi Credits',
	},
	{
		id: 'gpt-5',
		label: 'GPT-5 Mini',
		group: 'byok',
		badge: 'BYOK',
		note: 'Billed via your connected OpenAI key',
		provider: 'OpenAI',
	},
];

export const THINKING_LEVELS = ['Low', 'Medium', 'High'] as const;

export const COMMUNITY_BUILDS: CommunityBuild[] = [
	{
		id: 'cb-kopi',
		name: 'Kopi Senja POS',
		category: 'E-commerce',
		author: 'Raka · Bandung',
		thumbnail: '/redesign/thumb-kopi-pos.jpg',
		prompt: 'Bangun aplikasi kasir & menu pre-order QRIS seperti Kopi Senja POS lengkap dengan struk digital.',
	},
	{
		id: 'cb-invoice',
		name: 'Kasir & Invoice UMKM',
		category: 'Business',
		author: 'Dimas · Surabaya',
		thumbnail: '/redesign/thumb-kasir-invoice.jpg',
		prompt: 'Buat dashboard bisnis untuk kelola invoice klien, status bayar, dan rekap kas bulanan.',
	},
	{
		id: 'cb-studio',
		name: 'Bima Studio Portfolio',
		category: 'Portfolio',
		author: 'Bima · Yogyakarta',
		thumbnail: '/redesign/thumb-bima-portfolio.jpg',
		prompt: 'Bangun website portfolio desainer minimalis dengan showcase proyek dan form booking konsultasi.',
	},
];

const INITIAL_CHATS: ChatThread[] = [
	{
		id: 'crew-nomi',
		title: 'Nomi',
		roleTag: 'Team lead',
		group: 'needs',
		agent: 'nomi',
		updated: '14:26',
		unread: 1,
		needsYou: true,
		linkedAppId: 'app-warung',
		preview: 'Ready to publish Warung Kopi v3 live?',
		messages: [
			{
				id: 'mn-1',
				sender: 'assistant',
				agent: 'nomi',
				time: '14:26',
				elapsed: '3s',
				text: 'Dua hal butuh keputusanmu hari ini:\n1. Warung Kopi Menu v3 (struk digital & void order) lolos semua cek—siap publish ke warung-kopi.nomi.build.\n2. Tagihan Roastery Malabar Rp 1.150.000 jatuh tempo pukul 16:00 WIB.',
				blocks: [
					{
						kind: 'project',
						appId: 'app-warung',
						name: 'Warung Kopi Menu',
						status: '2 changes ready to publish',
						url: 'warung-kopi.nomi.build',
						summary: 'Receipt view, Void order & QRIS checkout verified',
					},
				],
				followUps: [
					'Langsung publish Warung Kopi Menu v3',
					'Minta Dana kirim draft konfirmasi transfer ke Roastery Malabar',
				],
			},
		],
	},
	{
		id: 'room-warung',
		title: 'warung-kopi',
		roleTag: 'Crew room',
		group: 'workspace',
		agent: 'koda',
		members: ['nomi', 'koda', 'dana', 'sora'],
		updated: '14:18',
		unread: 0,
		linkedAppId: 'app-warung',
		preview: 'Koda: Receipt page & Void flow passed…',
		messages: [
			{
				id: 'mr-1',
				sender: 'user',
				time: '14:02',
				text: 'Bantu tambahin pembayaran QRIS di Warung Kopi Bu Siti sama cek ulang potongan biaya dari mutasi BCA bulan ini.',
				files: ['bca-sep-2026.pdf'],
			},
			{
				id: 'mr-2',
				sender: 'assistant',
				agent: 'dana',
				time: '14:03',
				elapsed: '7s',
				text: 'Sudah dicek di bca-sep-2026.pdf. Semua 14 transaksi QRIS di bawah Rp 500.000 tetap 0% MDR, total bersih minggu ini Rp 1.850.000.',
				activities: [
					{ tool: 'Analyzed', target: 'bca-sep-2026.pdf · pages 1–4', duration: '3.2s', kind: 'read', chips: ['bca-sep-2026.pdf', '14 QRIS transfers'] },
					{ tool: 'Matched', target: 'Micro-UMKM 0% MDR fee rules', duration: '2.4s', kind: 'check' },
				],
			},
			{
				id: 'mr-3',
				sender: 'assistant',
				agent: 'koda',
				time: '14:18',
				elapsed: '14s',
				text: 'Sudah saya pasang di Warung Kopi Menu v3—lengkap dengan halaman struk kertas dan tombol Void. Semua 8 tes lolos.',
				blocks: [
					{
						kind: 'project',
						appId: 'app-warung',
						name: 'Warung Kopi Menu',
						status: 'Live preview ready',
						url: 'warung-kopi.nomi.build',
						summary: 'Open Build Workspace to test Register & Orders',
					},
				],
			},
		],
	},
	{
		id: 'crew-koda',
		title: 'Koda',
		roleTag: 'Builder',
		group: 'crew',
		agent: 'koda',
		updated: '14:07',
		unread: 1,
		linkedAppId: 'app-warung',
		preview: 'v3 is ready: QRIS checkout & receipt…',
		messages: [
			{
				id: 'mk-1',
				sender: 'assistant',
				agent: 'koda',
				time: '14:05',
				elapsed: '9s',
				text: 'Update Warung Kopi Menu v3 sudah selesai di sandbox:\n• Halaman struk ala kertas kasir dengan tombol Print.\n• Tombol Void menyimpan riwayat pembatalan tanpa menghapus order.\n• Semua 8 pengujian otomatis lolos (0 error).',
			},
			{
				id: 'mk-2',
				sender: 'user',
				time: '14:06',
				text: 'Tampilkan preview banner promo QRIS sebelum kita publish.',
			},
			{
				id: 'mk-3',
				sender: 'assistant',
				agent: 'koda',
				time: '14:07',
				elapsed: '4s',
				text: 'Ini preview komponen promo QRIS yang terpasang di bagian atas menu Warung Kopi:',
				activities: [
					{ tool: 'Edited', target: 'QrisPromoBanner.svelte', duration: '1.4s', kind: 'edit', added: 42, removed: 6 },
					{
						tool: 'Checking mobile framing & contrast',
						detail: 'Kept headline and CTA scannable at 390px without clipping, and verified WCAG AA contrast over the soft Nomi Aura backdrop.',
						kind: 'think',
					},
					{ tool: 'Verified', target: '1280px & 390px checks', duration: '1.1s', kind: 'run', chips: ['1280px desktop', '390px mobile', '0 overflow'] },
				],
				blocks: [
					{
						kind: 'preview',
						title: 'QrisPromoBanner.svelte',
						badge: 'LIVE COMPONENT',
						headline: 'Bayar cepat pakai QRIS · 0% biaya admin',
						subline: 'Pesan dari meja, ambil dalam 10 menit tanpa antre di kasir.',
						cta: 'Buka Menu Warung Kopi',
						appId: 'app-warung',
						code: `<section class="qris-banner">\n  <span class="tag">QRIS · 0% ADMIN</span>\n  <h2>Bayar cepat pakai QRIS</h2>\n  <p>Ambil pesanan dalam 10 menit tanpa antre.</p>\n  <a href="/register">Buka Menu</a>\n</section>`,
					},
				],
				followUps: ['Buka di Build Workspace & tes checkout', 'Ganti warna tombol ke hijau emerald'],
			},
		],
	},
	{
		id: 'crew-dana',
		title: 'Dana',
		roleTag: 'Finance',
		group: 'crew',
		agent: 'dana',
		updated: '13:45',
		unread: 1,
		preview: '14 BCA transfers reconciled · Rp 1.850.000',
		messages: [
			{
				id: 'md-1',
				sender: 'user',
				time: '13:42',
				text: 'Rekap mutasi BCA minggu ini sama tandai invoice supplier yang jatuh tempo.',
				files: ['bca-sep-2026.pdf'],
			},
			{
				id: 'md-2',
				sender: 'assistant',
				agent: 'dana',
				time: '13:45',
				elapsed: '6s',
				text: 'Sudah direkap tanpa selisih. Total bersih QRIS minggu ini Rp 1.850.000, dan ada 1 tagihan Roastery Malabar (Rp 1.150.000) yang jatuh tempo hari ini jam 16:00 WIB.',
				activities: [
					{ tool: 'Analyzed', target: 'bca-sep-2026.pdf · 14 rows', duration: '3.1s', kind: 'read', chips: ['bca-sep-2026.pdf', '3 supplier invoices'] },
					{
						tool: 'Checking micro-UMKM fee rules',
						detail: 'All 14 daily coffee orders sit under Rp 500.000 (0% MDR), while 2 corporate catering transfers apply 0.7%.',
						kind: 'think',
					},
					{ tool: 'Checked', target: 'Due dates against today 16:00 WIB', duration: '1.9s', kind: 'check' },
				],
				blocks: [
					{
						kind: 'table',
						title: 'Ringkasan Kas Mingguan · Sep 2026',
						columns: ['Pos', 'Jumlah', 'Status'],
						rows: [
							['QRIS Order Harian (14×)', 'Rp 1.850.000', 'Masuk · 0% MDR'],
							['Katering Kantor (2×)', 'Rp 2.482.500', 'Masuk · 0,7% MDR'],
							['Invoice Roastery Malabar', 'Rp 1.150.000', 'Jatuh tempo 16:00'],
						],
					},
				],
				followUps: ['Ekspor rekap bulan ini ke CSV', 'Buat draft pesan konfirmasi transfer'],
			},
		],
	},
	{
		id: 'crew-sora',
		title: 'Sora',
		roleTag: 'Design',
		group: 'crew',
		agent: 'sora',
		updated: '12:30',
		unread: 0,
		linkedAppId: 'app-deck',
		preview: '6 promo slides for Matcha Oat Latte ready',
		messages: [
			{
				id: 'ms-1',
				sender: 'assistant',
				agent: 'sora',
				time: '12:30',
				elapsed: '11s',
				text: '6 slide promo Matcha Oat Latte dan tent card QR meja sudah selesai. Paletnya diselaraskan dengan tema hangat Warung Kopi Bu Siti.',
				blocks: [
					{
						kind: 'project',
						appId: 'app-deck',
						name: 'Deck Promo Kopi Susu',
						status: '6 slides ready',
						url: 'promo-kopi.nomi.build',
						summary: 'Instagram Story & table QR promo deck',
					},
				],
			},
		],
	},
	{
		id: 'crew-kala',
		title: 'Kala',
		roleTag: 'Schedule',
		group: 'crew',
		agent: 'kala',
		updated: '11:15',
		unread: 0,
		preview: 'Reminder set: Roastery Malabar · 16:00',
		messages: [
			{
				id: 'mka-1',
				sender: 'assistant',
				agent: 'kala',
				time: '11:15',
				elapsed: '2s',
				text: 'Pengingat bayar invoice Roastery Malabar (Rp 1.150.000) sudah terjadwal hari ini pukul 16:00 WIB, dan stok susu oat besok pukul 08:00 WIB.',
				followUps: ['Tambahkan jadwal tutup kasir harian jam 21:00 WIB'],
			},
		],
	},
	{
		id: 'crew-rena',
		title: 'Rena',
		roleTag: 'Research',
		group: 'crew',
		agent: 'rena',
		updated: 'Yesterday',
		unread: 1,
		preview: 'Compared 4 Bandung Arabica roasters…',
		messages: [
			{
				id: 'mre-1',
				sender: 'assistant',
				agent: 'rena',
				time: 'Yesterday',
				elapsed: '8s',
				text: 'Saya bandingkan 4 roastery Arabica Bandung untuk pasokan 20 kg/bulan. Roastery Malabar paling stabil di Rp 185.000/kg dengan kirim H+1 gratis.',
				blocks: [
					{
						kind: 'table',
						title: 'Perbandingan Roastery Arabica (20 kg/bln)',
						columns: ['Supplier', 'Harga / kg', 'Pengiriman'],
						rows: [
							['Roastery Malabar', 'Rp 185.000', 'Gratis · H+1'],
							['Kopi Garut Direct', 'Rp 178.000', 'Rp 45.000 · 2 hari'],
							['Lembang Craft Bean', 'Rp 195.000', 'Gratis · Same day'],
						],
					},
				],
			},
		],
	},
];

const INITIAL_APPS: AppProject[] = [
	{
		id: 'app-warung',
		name: 'Warung Kopi Menu',
		kind: 'web',
		workspace: 'Personal',
		status: 'live',
		agent: 'koda',
		url: 'warung-kopi.nomi.build',
		version: 'v3',
		unpublishedChanges: 2,
		updated: '4m ago',
		summary: 'Kasir tablet & pre-order QRIS untuk Warung Kopi Bu Siti',
		milestones: [
			{
				id: 'ms-3',
				version: 'v3',
				title: 'Add order history, digital receipt, and void',
				time: '12 mins ago',
				current: true,
				summary: 'Tap any order to view paper-style receipt, print, or void with reason.',
				duration: '2.4s',
				status: 'live',
			},
			{
				id: 'ms-2',
				version: 'v2',
				title: 'QRIS payment flow & pickup ETA badge',
				time: '2 hours ago',
				summary: 'Dynamic QRIS total calculation with 0% micro-UMKM MDR threshold.',
				duration: '2.9s',
				status: 'previous',
			},
			{
				id: 'ms-1',
				version: 'v1',
				title: 'Initial menu storefront & Postgres schema',
				time: 'Yesterday',
				summary: '12 drink items, stock badges, and pre-provisioned PostgreSQL database.',
				duration: '3.6s',
				status: 'previous',
			},
		],
		nextSteps: [
			{ id: 'nt-1', label: 'Order history, receipts, and void flow', done: true, prompt: 'Review receipt printing layout' },
			{ id: 'nt-2', label: 'Daily sales summary & cash vs QRIS breakdown', done: false, prompt: 'Tambahkan halaman Sales Reports dengan total harian Cash vs QRIS dan tombol export CSV.' },
			{ id: 'nt-3', label: 'WhatsApp pickup notification webhook', done: false, prompt: 'Tambahkan tombol kirim notifikasi WhatsApp saat status pesanan diubah ke Siap Diambil.' },
		],
		chat: [
			{
				id: 'bc-1',
				sender: 'user',
				time: '13:45',
				text: 'Tambahkan halaman riwayat order, cetak struk ala kertas kasir, dan tombol Void supaya pesanan batal tetap tercatat.',
			},
			{
				id: 'bc-2',
				sender: 'assistant',
				agent: 'koda',
				time: '13:46',
				elapsed: '14s',
				text: 'Sudah terpasang di v3. Kamu bisa langsung tes di Preview sebelah kanan: tambah pesanan di tab Menu, klik Bayar QRIS, lalu buka tab Orders untuk lihat struk kertas atau Void order.\n\nLangkah berikutnya yang sudah siap dikerjakan: Sales reports harian.',
				activities: [
					{ tool: 'Edited', target: 'src/routes/+page.svelte', duration: '3.1s', kind: 'edit', added: 68, removed: 12 },
					{ tool: 'Created', target: 'src/routes/api/orders/[id]/void/+server.ts', duration: '2.8s', kind: 'edit', added: 24 },
					{ tool: 'Ran', target: 'orders.spec.ts · 8/8 passed', duration: '1.9s', kind: 'run' },
				],
			},
		],
		files: [
			{
				path: 'src/routes/+page.svelte',
				folder: 'src/routes',
				language: 'svelte',
				lines: [
					'<script lang="ts">',
					"  import { createQrisOrder } from '$lib/payments/qris';",
					"  let cart = $state([{ name: 'Es Kopi Susu Gula Aren', price: 24000, qty: 2 }]);",
					'  const total = $derived(cart.reduce((sum, item) => sum + item.price * item.qty, 0));',
					'  async function checkout() {',
					'    const invoice = await createQrisOrder({ items: cart, total });',
					'    return invoice;',
					'  }',
					'</script>',
				],
			},
			{
				path: 'src/lib/payments/qris.ts',
				folder: 'src/lib/payments',
				language: 'ts',
				lines: [
					'export async function createQrisOrder(input: { total: number }) {',
					'  const mdrRate = input.total <= 500_000 ? 0 : 0.007;',
					'  const fee = Math.round(input.total * mdrRate);',
					"  return { total: input.total, fee, expiresIn: '15m', currency: 'IDR' };",
					'}',
				],
			},
			{
				path: 'src/routes/api/orders/[id]/void/+server.ts',
				folder: 'src/routes/api/orders',
				language: 'ts',
				lines: [
					"import { json } from '@sveltejs/kit';",
					'export async function POST({ params, request }) {',
					'  const { reason } = await request.json();',
					"  return json({ id: params.id, status: 'VOID', reason });",
					'}',
				],
			},
		],
		tables: [
			{
				name: 'menu_items',
				rowsCount: 12,
				columns: ['id', 'name', 'category', 'price_idr', 'stock'],
				rows: [
					['1', 'Es Kopi Susu Gula Aren', 'Coffee', '24000', '42'],
					['2', 'Matcha Oat Latte', 'Non-Coffee', '32000', '18'],
					['3', 'Croissant Butter', 'Pastry', '28000', '9'],
					['4', 'Americano Arabica', 'Coffee', '20000', '60'],
				],
			},
			{
				name: 'orders',
				rowsCount: 48,
				columns: ['order_no', 'customer', 'payment', 'total_idr', 'status'],
				rows: [
					['#0048', 'Dina R.', 'QRIS', '56000', 'Paid'],
					['#0047', 'Raka P.', 'Cash', '48000', 'Paid'],
					['#0046', 'Siti W.', 'QRIS', '32000', 'Void'],
					['#0045', 'Andi K.', 'QRIS', '84000', 'Paid'],
				],
			},
			{
				name: 'qris_payments',
				rowsCount: 39,
				columns: ['ref_id', 'order_no', 'amount_idr', 'mdr_fee', 'settled_at'],
				rows: [
					['QR-9921', '#0048', '56000', '0', '14:04 WIB'],
					['QR-9919', '#0045', '84000', '0', '13:41 WIB'],
					['QR-9914', '#0041', '540000', '3780', '12:15 WIB'],
				],
			},
		],
		issues: [
			{ id: 'ISS-12', title: 'Add daily Sales Reports with Cash vs QRIS split', status: 'todo', tag: 'Feature', prompt: 'Build a Sales Reports tab showing daily revenue split by QRIS and Cash.' },
			{ id: 'ISS-11', title: 'Low-stock alert when pastry drops below 5', status: 'in_progress', tag: 'Inventory', prompt: 'Show an amber low-stock badge when any menu item stock is under 5.' },
			{ id: 'ISS-10', title: 'Paper-style receipt print view & Void stamp', status: 'done', tag: 'POS', prompt: 'Polish receipt thermal printer CSS.' },
		],
		consoleLines: [
			{ time: '14:01:12', level: 'info', text: 'Sandbox started · node 22 · PostgreSQL 16 connected' },
			{ time: '14:01:14', level: 'ok', text: 'vite dev ready on internal preview (248ms)' },
			{ time: '14:02:40', level: 'ok', text: 'POST /api/orders 201 · #0048 · 18ms' },
			{ time: '14:03:05', level: 'ok', text: 'svelte-check passed · 0 errors · 0 warnings' },
		],
		traffic: [
			{ label: '09:00', value: 24 },
			{ label: '10:00', value: 42 },
			{ label: '11:00', value: 38 },
			{ label: '12:00', value: 86 },
			{ label: '13:00', value: 94 },
			{ label: '14:00', value: 68 },
		],
		secrets: [
			{ name: 'QRIS_MERCHANT_ID', updated: '2 hours ago', by: 'Budi Santoso' },
			{ name: 'WHATSAPP_WEBHOOK_KEY', updated: 'Yesterday', by: 'Budi Santoso' },
		],
		members: [
			{ name: 'Budi Santoso', email: 'budi@warungkopi.id', role: 'Owner', online: true },
			{ name: 'Siti Rahma', email: 'siti@warungkopi.id', role: 'Editor', online: true },
		],
	},
	{
		id: 'app-laundry',
		name: 'Laundry Bu Ani Tracker',
		kind: 'web',
		workspace: 'Personal',
		status: 'building',
		agent: 'koda',
		url: 'laundry-bu-ani.nomi.build',
		version: 'v1',
		unpublishedChanges: 1,
		updated: '1h ago',
		summary: 'Pelacak cucian kiloan, timbangan, dan notif ambil via WhatsApp',
		milestones: [
			{
				id: 'lm-1',
				version: 'v1',
				title: 'Order intake form & kiloan pricing table',
				time: '1 hour ago',
				current: true,
				summary: 'Supports Reguler (Rp 7.000/kg) and Express 6 jam (Rp 12.000/kg).',
				duration: '3.1s',
				status: 'live',
			},
		],
		nextSteps: [
			{ id: 'lnt-1', label: 'Confirm express tariff & pick-up radius', done: false, prompt: 'Tambahkan ongkir antar-jemput Rp 5.000 untuk jarak di atas 2 km.' },
		],
		chat: [
			{
				id: 'lc-1',
				sender: 'assistant',
				agent: 'koda',
				time: '13:10',
				elapsed: '9s',
				text: 'Form terima cucian dan status cuci/setrika/siap ambil sudah aktif. Mau sekalian tambahkan ongkir antar-jemput otomatis?',
			},
		],
		files: [
			{
				path: 'src/routes/+page.svelte',
				folder: 'src/routes',
				language: 'svelte',
				lines: [
					'<script lang="ts">',
					'  let kg = $state(3);',
					'  let express = $state(false);',
					'  const price = $derived(kg * (express ? 12000 : 7000));',
					'</script>',
				],
			},
		],
		tables: [
			{
				name: 'laundry_orders',
				rowsCount: 19,
				columns: ['ticket', 'customer', 'weight_kg', 'service', 'status'],
				rows: [
					['LD-109', 'Pak Hendra', '4.5', 'Reguler', 'Setrika'],
					['LD-108', 'Mbak Nia', '2.0', 'Express', 'Siap Ambil'],
				],
			},
		],
		issues: [
			{ id: 'LAU-4', title: 'Add delivery fee toggle (> 2km)', status: 'todo', tag: 'Pricing', prompt: 'Add optional Rp 5.000 delivery fee checkbox to order intake.' },
		],
		consoleLines: [{ time: '13:10:02', level: 'ok', text: 'Dev sandbox running · 0 errors' }],
		traffic: [
			{ label: '09:00', value: 12 },
			{ label: '10:00', value: 18 },
			{ label: '11:00', value: 22 },
			{ label: '12:00', value: 15 },
			{ label: '13:00', value: 29 },
			{ label: '14:00', value: 21 },
		],
		secrets: [{ name: 'WA_SENDER_TOKEN', updated: 'Yesterday', by: 'Budi Santoso' }],
		members: [{ name: 'Budi Santoso', email: 'budi@warungkopi.id', role: 'Owner', online: true }],
	},
	{
		id: 'app-deck',
		name: 'Deck Promo Kopi Susu',
		kind: 'presentation',
		workspace: 'Personal',
		status: 'live',
		agent: 'sora',
		url: 'promo-kopi.nomi.build',
		version: 'v2',
		unpublishedChanges: 0,
		updated: 'Yesterday',
		summary: '6 slide promo Matcha Oat Latte & QR tent-card kasir',
		milestones: [
			{
				id: 'dm-2',
				version: 'v2',
				title: '6 slides + QR storefront link',
				time: 'Yesterday',
				current: true,
				summary: 'Export-ready PDF & Instagram Story ratio.',
				duration: '1.8s',
				status: 'live',
			},
		],
		nextSteps: [
			{ id: 'dnt-1', label: 'Export high-res PNG for Instagram Story', done: false, prompt: 'Tambahkan slide khusus promo bundling kopi + croissant Rp 45.000.' },
		],
		chat: [
			{
				id: 'dc-1',
				sender: 'assistant',
				agent: 'sora',
				time: 'Yesterday',
				elapsed: '11s',
				text: '6 slide promo sudah siap ditinjau. Kamu bisa ubah teks headline langsung atau minta varian warna untuk menu pagi.',
			},
		],
		files: [
			{
				path: 'slides/deck.json',
				folder: 'slides',
				language: 'json',
				lines: ['{', '  "title": "Promo Matcha Oat Latte",', '  "slides": 6,', '  "qrTarget": "https://warung-kopi.nomi.build"', '}'],
			},
		],
		tables: [],
		issues: [],
		consoleLines: [{ time: 'Yesterday', level: 'ok', text: '6 slides rendered cleanly' }],
		traffic: [
			{ label: '09:00', value: 8 },
			{ label: '10:00', value: 14 },
			{ label: '11:00', value: 19 },
			{ label: '12:00', value: 11 },
			{ label: '13:00', value: 16 },
			{ label: '14:00', value: 12 },
		],
		secrets: [],
		members: [{ name: 'Budi Santoso', email: 'budi@warungkopi.id', role: 'Owner', online: true }],
	},
];

const INITIAL_INBOX: InboxEntry[] = [
	{
		id: 'in-1',
		kind: 'needs',
		agent: 'koda',
		title: 'Warung Kopi Menu has 2 unpublished changes',
		detail: 'Receipt page & Void order passed checks. Ready to publish as v4.',
		time: '4m ago',
		read: false,
		target: { mode: 'app', id: 'app-warung', tool: 'preview' },
	},
	{
		id: 'in-2',
		kind: 'reminder',
		agent: 'kala',
		title: 'Bayar invoice Roastery Malabar · Rp 1.150.000',
		detail: 'Jatuh tempo hari ini pukul 16:00 WIB · dari chat Dana',
		time: 'Today 16:00',
		read: false,
		done: false,
		target: { mode: 'agent', id: 'crew-dana' },
	},
	{
		id: 'in-3',
		kind: 'needs',
		agent: 'koda',
		title: 'Laundry Bu Ani menunggu konfirmasi ongkir',
		detail: 'Konfirmasi tarif antar-jemput > 2 km sebelum deploy pertama.',
		time: '1h ago',
		read: false,
		target: { mode: 'app', id: 'app-laundry', tool: 'preview' },
	},
	{
		id: 'in-4',
		kind: 'update',
		agent: 'dana',
		title: 'Rekap mingguan BCA selesai · Rp 1.850.000 bersih',
		detail: '14 transaksi QRIS sudah dicocokkan tanpa selisih.',
		time: '2h ago',
		read: true,
		target: { mode: 'agent', id: 'crew-dana' },
	},
];

export class NomiRedesignStore {
	mode = $state<WorkspaceMode>('agent');
	agentPage = $state<AgentPage>('home');
	activeChatId = $state<string>('crew-koda');
	activeAppId = $state<string>('app-warung');
	activeAppTool = $state<AppTool>('preview');

	theme = $state<ThemeMode>('dark');
	railOpen = $state<boolean>(true);
	consoleOpen = $state<boolean>(false);
	previewDevice = $state<'desktop' | 'phone'>('desktop');
	mobileBuildPane = $state<MobileBuildPane>('chat');
	mobileToolsOpen = $state<boolean>(false);
	searchOpen = $state<boolean>(false);
	publishOpen = $state<boolean>(false);
	exportOpen = $state<boolean>(false);
	newAppOpen = $state<boolean>(false);

	models = $state<ModelOption[]>(MODELS);
	selectedModel = $state<string>(MODELS[0].id);
	selectedThinking = $state<(typeof THINKING_LEVELS)[number]>('High');
	person = $state<{ name: string; firstName: string; initials: string; plan: string }>({ name: 'Budi Santoso', firstName: 'Budi', initials: 'BS', plan: 'Starter Plan' });
	planCard = $state<{ title: string; share: number; usage: string; reset: string } | null>({ title: 'Starter plan', share: 0.62, usage: '62% credits used', reset: 'Resets 1 Oct' });
	activeWorkspace = $state<string>('Personal');
	workspaces = $state<{ name: string; meta: string }[]>([
		{ name: 'Personal', meta: '3 apps · 6 crew' },
		{ name: 'Warung Kopi Team', meta: '2 members · 1 live app' },
	]);
	streaming = $state<boolean>(false);
	streamingAgent = $state<CrewId>('nomi');
	quotedFile = $state<string | null>(null);

	chats = $state<ChatThread[]>(INITIAL_CHATS);
	apps = $state<AppProject[]>(INITIAL_APPS);
	inbox = $state<InboxEntry[]>(INITIAL_INBOX);
	crew = $state<CrewProfile[]>(CREW_LIST);
	toasts = $state<ToastItem[]>([]);
	nextToastId = 1;
	demo = $state<DemoState | null>(null);
	liveSteps = $state<ActivityItem[] | null>(null);

	get activeChat(): ChatThread {
		return this.chats.find((c) => c.id === this.activeChatId) ?? this.chats[0];
	}

	get activeApp(): AppProject {
		return this.apps.find((a) => a.id === this.activeAppId) ?? this.apps[0];
	}

	get unreadCount(): number {
		return this.chats.reduce((sum, chat) => sum + chat.unread, 0);
	}

	get crewUnreadCount(): number {
		return this.chats.reduce((sum, chat) => sum + chat.unread + (chat.needsYou ? 1 : 0), 0);
	}

	get currentModelLabel(): string {
		return this.models.find((m) => m.id === this.selectedModel)?.label ?? this.models[0]?.label ?? '';
	}

	toast(title: string, detail?: string, tone: 'ok' | 'info' = 'ok') {
		const id = this.nextToastId++;
		this.toasts = [...this.toasts, { id, title, detail, tone }];
		setTimeout(() => {
			this.toasts = this.toasts.filter((t) => t.id !== id);
		}, 3800);
	}

	openHome() {
		this.mode = 'agent';
		this.agentPage = 'home';
	}

	composerFocus = $state(0);
	enterSends = $state(true);
	startsWith = $state<CrewId | null>(null);
	liveSearch = false;
	found = $state<SearchGroup[] | null>(null);
	searching = $state(false);
	searchFailed = $state(false);

	lookUp(_query: string) {}

	searchLabel(_kind: SearchGroup['kind']): string {
		return '';
	}

	openFound(_href: string) {}

	uploads: ComposerUploads | null = null;
	uploadNote = $state('');
	voiceInput = true;

	get uploadHint(): string {
		return '';
	}

	get uploadsBlocked(): boolean {
		return false;
	}

	fileDetail(_chip: Chip): string {
		return '';
	}

	focusComposer() {
		this.openHome();
		this.composerFocus += 1;
	}

	composerPrefill = '';

	askCrew(member: CrewProfile) {
		this.composerPrefill = member.id === 'nomi' ? '' : `@${member.name} `;
		this.focusComposer();
	}

	openCrewList() {
		this.mode = 'agent';
		this.agentPage = 'crew';
	}

	openChat(id: string) {
		this.activeChatId = id;
		const found = this.chats.find((c) => c.id === id);
		if (found) found.unread = 0;
		this.mode = 'agent';
		this.agentPage = 'chat';
	}

	openAppsList() {
		this.mode = 'agent';
		this.agentPage = 'apps';
	}

	openInbox() {
		this.mode = 'agent';
		this.agentPage = 'inbox';
	}

	openSettings() {
		this.mode = 'agent';
		this.agentPage = 'settings';
	}

	openAuth() {
		this.mode = 'agent';
		this.agentPage = 'auth';
	}

	openOnboarding() {
		this.mode = 'agent';
		this.agentPage = 'onboarding';
	}

	openApp(id: string, tool: AppTool = 'preview') {
		this.activeAppId = id;
		this.activeAppTool = tool;
		this.mode = 'app';
	}

	toggleTheme() {
		this.theme = this.theme === 'dark' ? 'light' : 'dark';
	}

	switchWorkspace(name: string) {
		this.activeWorkspace = name;
		this.toast(`Switched to ${name}`, this.workspaces.find((ws) => ws.name === name)?.meta, 'info');
	}

	copyLiveLink() {
		this.toast('Live link copied', `https://${this.activeApp.url}`, 'info');
	}

	openLiveLink() {
		this.toast('Opening preview', `https://${this.activeApp.url}`, 'info');
	}

	startNewChat(text: string, agent: CrewId = 'nomi', files: string[] = []) {
		const clean = text.trim();
		if (!clean) return;
		const existing = this.chats.find((c) => c.id === `crew-${agent}`);
		if (existing) {
			this.openChat(existing.id);
			this.sendChatMessage(clean, agent, files);
			return;
		}
		const id = `chat-${Date.now()}`;
		const title = clean.length > 36 ? `${clean.slice(0, 36)}…` : clean;
		this.chats = [
			{
				id,
				title,
				roleTag: 'Chat',
				group: 'crew',
				agent,
				updated: 'Just now',
				unread: 0,
				preview: clean,
				messages: [
					{
						id: `msg-${Date.now()}`,
						sender: 'user',
						time: 'Just now',
						text: clean,
						files: files.length ? files : undefined,
					},
				],
			},
			...this.chats,
		];
		this.openChat(id);
		this.simulateCrewReply(id, agent, clean);
	}

	sendChatMessage(text: string, agent: CrewId, files: string[] = []) {
		const clean = text.trim();
		if (!clean) return;
		const chat = this.activeChat;
		chat.messages = [
			...chat.messages,
			{
				id: `msg-${Date.now()}`,
				sender: 'user',
				time: 'Just now',
				text: clean,
				files: files.length ? files : undefined,
			},
		];
		chat.updated = 'Just now';
		chat.unread = 0;
		chat.needsYou = false;
		this.simulateCrewReply(chat.id, agent, clean);
	}

	simulateCrewReply(chatId: string, agent: CrewId, prompt: string) {
		this.streaming = true;
		this.streamingAgent = agent;
		setTimeout(() => {
			const chat = this.chats.find((c) => c.id === chatId);
			if (!chat) {
				this.streaming = false;
				return;
			}
			const replyText =
				agent === 'dana'
					? `Sudah saya hitung berdasarkan catatan terakhir untuk "${prompt}". Semua angka cocok tanpa selisih—klik jika mau langsung diekspor ke CSV.`
					: agent === 'koda'
						? `Siap! Perubahan untuk "${prompt}" sudah aktif di sandbox. Kamu bisa langsung cek Preview atau klik Open Workspace.`
						: agent === 'sora'
							? `Konsep visual untuk "${prompt}" sudah siap dengan tata letak bersih dan siap ekspor.`
							: agent === 'kala'
								? `Jadwal dan pengingat untuk "${prompt}" sudah saya pasang di Asia/Jakarta (WIB).`
								: agent === 'rena'
									? `Saya sudah bandingkan opsi terbaik untuk "${prompt}" beserta estimasi harga dan waktu kirimnya.`
									: `Sudah saya koordinasikan ke kru yang tepat untuk "${prompt}". Kamu bisa langsung lanjutkan atau pantau progresnya di sini.`;
			chat.messages = [
				...chat.messages,
				{
					id: `reply-${Date.now()}`,
					sender: 'assistant',
					agent,
					time: 'Just now',
					elapsed: '4s',
					text: replyText,
					activities: [
						{ tool: 'Analyze request', target: prompt.slice(0, 44), duration: '1.6s' },
						{ tool: 'Sync workspace', target: 'Personal · Warung Kopi Bu Siti', duration: '1.8s' },
					],
					blocks:
						agent === 'koda'
							? [
									{
										kind: 'project',
										appId: 'app-warung',
										name: 'Warung Kopi Menu',
										status: 'Preview updated',
										url: 'warung-kopi.nomi.build',
										summary: 'Open Build Workspace to test changes live',
									},
								]
							: undefined,
				},
			];
			chat.preview = replyText.slice(0, 56);
			this.streaming = false;
		}, 2600);
	}

	startNewApp(name: string, kind: ProjectKind, prompt: string) {
		const cleanName = name.trim() || 'Untitled App';
		const slug = cleanName.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/(^-|-$)/g, '') || 'nomi-app';
		const id = `app-${Date.now()}`;
		const leadAgent: CrewId = kind === 'presentation' ? 'sora' : 'koda';
		const newApp: AppProject = {
			id,
			name: cleanName,
			kind,
			workspace: 'Personal',
			status: 'building',
			agent: leadAgent,
			url: `${slug}.nomi.build`,
			version: 'v1',
			unpublishedChanges: 1,
			updated: 'Just now',
			summary: prompt.trim() || 'New app workspace created with Nomi',
			milestones: [
				{
					id: `ms-${Date.now()}`,
					version: 'v1',
					title: 'Initial scaffold & sandbox runtime',
					time: 'Just now',
					current: true,
					summary: prompt.trim() || 'Created base routes and database schema.',
					duration: '2.1s',
					status: 'live',
				},
			],
			nextSteps: [
				{ id: `ns-${Date.now()}`, label: 'Review initial preview & data schema', done: false, prompt: 'Tambahkan data contoh realistis dan tombol aksi utama.' },
			],
			chat: [
				{
					id: `bc-u-${Date.now()}`,
					sender: 'user',
					time: 'Just now',
					text: prompt.trim() || `Bangun ${cleanName}`,
				},
				{
					id: `bc-a-${Date.now() + 1}`,
					sender: 'assistant',
					agent: leadAgent,
					time: 'Just now',
					elapsed: '6s',
					text: `${cleanName} sudah dibuat dan sandbox-nya langsung aktif. Preview awal sudah tampil di sebelah kanan—beri tahu bagian mana yang mau kamu ubah duluan.`,
					activities: [
						{ tool: 'Provision sandbox', target: `${slug}.nomi.build`, duration: '2.1s' },
						{ tool: 'Generate routes', target: 'src/routes/+page.svelte', duration: '3.4s' },
					],
				},
			],
			files: INITIAL_APPS[0].files,
			tables: INITIAL_APPS[0].tables,
			issues: [],
			consoleLines: [{ time: 'Just now', level: 'ok', text: `Sandbox ready for ${cleanName}` }],
			traffic: INITIAL_APPS[0].traffic,
			secrets: [],
			members: INITIAL_APPS[0].members,
		};
		this.apps = [newApp, ...this.apps];
		this.newAppOpen = false;
		this.openApp(id, 'preview');
		this.toast(`${cleanName} created`, 'Sandbox is running and ready to preview');
	}

	sendBuildPrompt(text: string) {
		const clean = text.trim();
		if (!clean) return;
		const app = this.activeApp;
		const quoted = this.quotedFile;
		this.quotedFile = null;
		app.chat = [
			...app.chat,
			{
				id: `bm-${Date.now()}`,
				sender: 'user',
				time: 'Just now',
				text: clean,
				files: quoted ? [quoted] : undefined,
			},
		];
		this.streaming = true;
		this.streamingAgent = app.agent;
		setTimeout(() => {
			const nextNum = app.milestones.length + 1;
			const nextVer = `v${nextNum}`;
			app.milestones = [
				{
					id: `ms-${Date.now()}`,
					version: nextVer,
					title: clean.length > 48 ? `${clean.slice(0, 48)}…` : clean,
					time: 'Just now',
					current: true,
					summary: 'Updated preview and verified checks in sandbox.',
					duration: '2.2s',
					status: 'live',
				},
				...app.milestones.map((m) => ({ ...m, current: false, status: 'previous' as const })),
			];
			app.version = nextVer;
			app.unpublishedChanges += 1;
			app.updated = 'Just now';
			app.consoleLines = [
				...app.consoleLines,
				{ time: 'Just now', level: 'ok', text: `${nextVer} built cleanly · svelte-check 0 errors (2.2s)` },
			];
			app.chat = [
				...app.chat,
				{
					id: `ba-${Date.now()}`,
					sender: 'assistant',
					agent: app.agent,
					time: 'Just now',
					elapsed: '6s',
					text: `Selesai di ${nextVer}. Preview di sebelah kanan sudah langsung ter-update dan pemeriksaan tipe lolos 0 error. Klik Publish di kanan atas kapan pun kamu siap menayangkannya ke live URL.`,
					activities: [
						{ tool: 'Update code', target: quoted ?? 'src/routes/+page.svelte', duration: '3.2s' },
						{ tool: 'Verify build', target: 'svelte-check · 0 errors', duration: '2.2s' },
					],
				},
			];
			this.streaming = false;
			this.toast(`Updated to ${nextVer}`, 'Preview refreshed with 0 errors');
		}, 2600);
	}

	publishActiveApp() {
		const app = this.activeApp;
		app.status = 'live';
		app.unpublishedChanges = 0;
		app.updated = 'Just now';
		app.consoleLines = [
			...app.consoleLines,
			{ time: 'Just now', level: 'ok', text: `Published ${app.version} live to https://${app.url}` },
		];
		this.inbox = this.inbox.map((item) =>
			item.target?.id === app.id && item.kind === 'needs' ? { ...item, done: true, read: true } : item,
		);
		this.publishOpen = false;
		this.toast(`Published ${app.name} (${app.version})`, `Live at ${app.url}`);
	}

	restoreMilestone(milestoneId: string) {
		const app = this.activeApp;
		const target = app.milestones.find((m) => m.id === milestoneId);
		if (!target) return;
		app.milestones = app.milestones.map((m) => ({
			...m,
			current: m.id === milestoneId,
			status: m.id === milestoneId ? 'live' : 'previous',
		}));
		app.version = target.version;
		this.toast(`Switched preview to ${target.version}`, target.title, 'info');
	}

	addQuickReminder(line: string) {
		const clean = line.trim();
		if (!clean) return;
		this.inbox = [
			{
				id: `rem-${Date.now()}`,
				kind: 'reminder',
				agent: 'kala',
				title: clean,
				detail: 'Scheduled via Quick Reminder · Asia/Jakarta (WIB)',
				time: 'Tomorrow 09:00',
				read: false,
				done: false,
			},
			...this.inbox,
		];
		this.toast('Reminder added', clean);
	}

	markAllInboxRead() {
		this.inbox = this.inbox.map((item) => ({ ...item, read: true }));
		this.chats = this.chats.map((c) => ({ ...c, unread: 0 }));
		this.toast('All caught up', 'Everything marked as read', 'info');
	}

	toggleInboxDone(id: string) {
		this.inbox = this.inbox.map((item) => (item.id === id ? { ...item, done: !item.done, read: true } : item));
	}
}
