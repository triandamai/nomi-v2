// A stand-in for the backend API, for the e2e smoke tests: it accepts the access token
// `e2e-token`, renews `e2e-refresh` into it, and serves the person's activity feed.
import { createServer } from 'node:http';
import { WebSocketServer } from 'ws';

const port = Number(process.env.STUB_API_PORT ?? 4180);
/** The device id that sees Nomi down for maintenance (smoke.e2e.ts). */
const MAINTENANCE_DEVICE = '00000000-0000-4000-8000-00000000d0e5';
const BETA_CLOSED_DEVICE = '00000000-0000-4000-8000-0000000be7a0';
const stubReferralState = {
	displayName: 'Alice W.',
	disqualified: false,
	reason: '',
	campaigns: [
		{
			id: 'camp-1',
			wave: 1,
			subject: 'Kenalan dulu, gua Trian dari Nomi',
			body: 'Makasih udah gabung daftar tunggu Nomi.',
			action_label: 'Baca manifestonya',
			action_url: '/manifesto',
			sender: 'ceo',
			audience: {},
			status: 'draft',
			created_at: '2026-12-18T08:00:00Z',
			sent_at: null,
			queued: 0,
			sent: 0,
			failed: 0,
			unsubscribed: 0,
		},
	],
};

const LEGAL = {
	privasi: {
		slug: 'privasi',
		titles: { id: 'Kebijakan Privasi', en: 'Privacy Policy' },
		summaries: { id: 'Data pribadi apa yang diproses Nomi.', en: 'What personal data Nomi processes.' },
		body: { id: '## Ringkasan\n\nKami memproses data yang Anda berikan. Lihat [Syarat dan Ketentuan](/legal/ketentuan).\n\n## 1. Siapa kami\n\nPT Gak Kemahalan Gak Kemurahan.', en: '## Summary\n\nWe process the data you give us. See the [Terms](/legal/ketentuan).\n\n## 1. Who we are\n\nPT Gak Kemahalan Gak Kemurahan.' },
	},
	ketentuan: {
		slug: 'ketentuan',
		titles: { id: 'Syarat dan Ketentuan', en: 'Terms of Service' },
		summaries: { id: 'Aturan memakai Nomi.', en: 'The rules for using Nomi.' },
		body: { id: '## 1. Akun\n\nSatu akun per orang.', en: '## 1. Accounts\n\nOne account per person.' },
	},
};

const server = createServer((req, res) => {
	if (req.method === 'POST' && req.url === '/api/auth/refresh') {
		let body = '';
		req.on('data', (chunk) => (body += chunk));
		req.on('end', () => {
			const { refresh_token } = JSON.parse(body || '{}');
			if (refresh_token !== 'e2e-refresh') return res.writeHead(401).end();
			res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ access_token: 'e2e-token' }));
		});
		return;
	}
	if (req.url === '/health') return res.writeHead(200).end('ok');
	// Down for maintenance, but only for the browser whose device id says so (the frontend sends
	// X-Device-Id on every call), so the other tests run as usual.
	if (req.url === '/api/maintenance') {
		const down = req.headers['x-device-id'] === MAINTENANCE_DEVICE;
		const state = down ? { enabled: true, message: 'Moving to a bigger database.', until: '2026-11-10T14:00:00Z' } : { enabled: false, message: null, until: null };
		return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(state));
	}
	if (req.url === '/api/waitlist/status') {
		const beta = req.headers['x-device-id'] === BETA_CLOSED_DEVICE ? 'closed' : 'open';
		return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ open: true, closed_message: '', launch_date: '2027-02-07', beta }));
	}
	if (req.method === 'GET' && req.url?.startsWith('/api/waitlist/referrer/')) {
		const code = decodeURIComponent(req.url.slice('/api/waitlist/referrer/'.length)).toUpperCase();
		const valid = code === 'ALICE123';
		return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ valid, display_name: valid ? 'Alice W.' : '' }));
	}
	if (req.method === 'POST' && req.url === '/api/waitlist/verify') {
		let body = '';
		req.on('data', (chunk) => (body += chunk));
		req.on('end', () => {
			const { token = '' } = JSON.parse(body || '{}');
			if (token !== 'a'.repeat(64) && token !== 'b'.repeat(64)) {
				return res.writeHead(404, { 'content-type': 'application/json' }).end(JSON.stringify({ error: 'invalid_token' }));
			}
			const emptyBoard = token === 'b'.repeat(64);
			const payload = {
				email: emptyBoard ? 'baru@warungkopi.id' : 'alice@kopisenja.id',
				status: 'waiting',
				already_verified: false,
				referral_code: emptyBoard ? 'BARU2027' : 'ALICE123',
				display_name: emptyBoard ? 'Baru B.' : stubReferralState.displayName,
				verified_referrals: emptyBoard ? 0 : 12,
				pending_referrals: emptyBoard ? 0 : 3,
				rank: emptyBoard ? null : 1,
				reward_tokens: emptyBoard ? 0 : 100_000_000,
				disqualified: false,
				total_participants: emptyBoard ? 1 : 482,
				prize_tiers: [
					{ rank_from: 1, rank_to: 1, tokens: 100_000_000 },
					{ rank_from: 2, rank_to: 2, tokens: 50_000_000 },
					{ rank_from: 3, rank_to: 3, tokens: 10_000_000 },
					{ rank_from: 4, rank_to: 10, tokens: 2_000_000 },
				],
				leaderboard: emptyBoard
					? []
					: [
							{ rank: 1, display_name: stubReferralState.displayName, verified_referrals: 12, reward_tokens: 100_000_000, is_you: true },
							{ rank: 2, display_name: 'Citra L.', verified_referrals: 9, reward_tokens: 50_000_000, is_you: false },
							{ rank: 3, display_name: 'Doni P.', verified_referrals: 6, reward_tokens: 10_000_000, is_you: false },
							{ rank: 4, display_name: 'Kopi Senja', verified_referrals: 4, reward_tokens: 2_000_000, is_you: false },
						],
			};
			return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(payload));
		});
		return;
	}
	if (req.method === 'PATCH' && req.url === '/api/waitlist/profile') {
		let body = '';
		req.on('data', (chunk) => (body += chunk));
		req.on('end', () => {
			const { display_name = '' } = JSON.parse(body || '{}');
			stubReferralState.displayName = String(display_name).trim() || 'Alice W.';
			res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ display_name: stubReferralState.displayName }));
		});
		return;
	}
	if (req.method === 'POST' && (req.url === '/api/waitlist' || req.url === '/api/waitlist/events')) {
		let body = '';
		req.on('data', (chunk) => (body += chunk));
		req.on('end', () => {
			const { email = '' } = JSON.parse(body || '{}');
			if (req.url === '/api/waitlist/events') return res.writeHead(204).end();
			if (email.endsWith('@mailinator.com')) return res.writeHead(400, { 'content-type': 'application/json' }).end(JSON.stringify({ error: 'disposable_email' }));
			res.writeHead(202).end();
		});
		return;
	}
	// The published legal documents (the backend's /api/legal/documents, edited in Admin): two of them.
	const legal = /^\/api\/legal\/documents(?:\/([a-z0-9-]+)(?:\/versions\/([^/?]+))?)?(?:\?|$)/.exec(req.url ?? '');
	if (legal) {
		const [, slug, version] = legal;
		const lang = new URL(req.url ?? '', 'http://stub').searchParams.get('lang') === 'en' ? 'en' : 'id';
		const json = (body) => res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(body));
		if (!slug) return json(Object.values(LEGAL).map((doc) => ({ slug: doc.slug, version: '1.0', effective_at: '2027-01-01T00:00:00Z', requires_acceptance: true, titles: doc.titles, summaries: doc.summaries })));
		const doc = LEGAL[slug];
		if (!doc || (version && version !== '1.0')) return res.writeHead(404).end();
		return json({
			slug,
			lang,
			version: '1.0',
			title: doc.titles[lang],
			summary: doc.summaries[lang],
			body_md: doc.body[lang],
			effective_at: '2027-01-01T00:00:00Z',
			published_at: '2026-12-15T00:00:00Z',
			history: [{ version: '1.0', effective_at: '2027-01-01T00:00:00Z', published_at: '2026-12-15T00:00:00Z', material: true }],
		});
	}
	if (req.method === 'POST' && req.url === '/api/analytics/events') {
		return res.writeHead(204).end();
	}
	const authHeader = req.headers.authorization ?? '';
	const isAdminToken =
		authHeader === 'Bearer e2e-admin-token' ||
		authHeader === 'Bearer e2e-admin-empty' ||
		authHeader === 'Bearer e2e-admin-error';
	if (isAdminToken && req.url === '/api/whoami') {
		return res
			.writeHead(200, { 'content-type': 'application/json' })
			.end(
				JSON.stringify({
					permissions: [
						'nomi:admin:dashboard:[view,write,manage]',
						'nomi:admin:user:[view]',
						'nomi:admin:waitlist:[view,write,manage]',
					],
				}),
			);
	}
	if (isAdminToken && req.url === '/api/profile') {
		return res
			.writeHead(200, { 'content-type': 'application/json' })
			.end(JSON.stringify({ display_name: 'Raka Pratama', avatar_url: null }));
	}
	if (isAdminToken && req.url?.startsWith('/api/admin/waitlist/referrals')) {
		const parsed = new URL(req.url, 'http://stub');
		if (req.method === 'PATCH' && parsed.pathname.endsWith('/eligibility')) {
			let body = '';
			req.on('data', (chunk) => (body += chunk));
			req.on('end', () => {
				const { disqualified = false, reason = '' } = JSON.parse(body || '{}');
				stubReferralState.disqualified = Boolean(disqualified);
				stubReferralState.reason = String(reason || '');
				res.writeHead(204).end();
			});
			return;
		}
		if (parsed.pathname === '/api/admin/waitlist/referrals.csv') {
			return res
				.writeHead(200, {
					'content-type': 'text/csv; charset=utf-8',
					'content-disposition': 'attachment; filename="nomi-waitlist-referrals-2026-12-18.csv"',
				})
				.end('rank,email,display_name,referral_code,verified_referrals,pending_referrals,same_ip_flagged,reward_tokens,disqualified,disqualified_reason\n1,alice@kopisenja.id,Alice W.,ALICE123,12,3,1,100000000,false,\n');
		}
		const aliceDisq = stubReferralState.disqualified;
		const rows = [
			{
				id: 'ref-1',
				rank: aliceDisq ? null : 1,
				email: 'alice@kopisenja.id',
				name: 'Alice Wijaya',
				display_name: stubReferralState.displayName,
				referral_code: 'ALICE123',
				verified_referrals: 12,
				pending_referrals: 3,
				same_ip_flagged_count: 1,
				reward_tokens: aliceDisq ? 0 : 100_000_000,
				disqualified: aliceDisq,
				disqualified_reason: stubReferralState.reason,
				created_at: '2026-12-15T10:00:00Z',
				last_referral_at: '2026-12-18T08:00:00Z',
			},
			{
				id: 'ref-2',
				rank: aliceDisq ? 1 : 2,
				email: 'citra@contoh.id',
				name: 'Citra Lestari',
				display_name: 'Citra L.',
				referral_code: 'CITRA456',
				verified_referrals: 9,
				pending_referrals: 1,
				same_ip_flagged_count: 0,
				reward_tokens: aliceDisq ? 100_000_000 : 50_000_000,
				disqualified: false,
				disqualified_reason: '',
				created_at: '2026-12-16T10:00:00Z',
				last_referral_at: '2026-12-18T07:00:00Z',
			},
		];
		return res.writeHead(200, { 'content-type': 'application/json' }).end(
			JSON.stringify({
				summary: {
					total_referrers: 18,
					total_referred_signups: 64,
					verified_referred_signups: 48,
					pending_referred_signups: 16,
					referral_share_pct: 32.5,
					total_prize_pool_tokens: 174_000_000,
				},
				prize_tiers: [
					{ rank_from: 1, rank_to: 1, tokens: 100_000_000 },
					{ rank_from: 2, rank_to: 2, tokens: 50_000_000 },
					{ rank_from: 3, rank_to: 3, tokens: 10_000_000 },
					{ rank_from: 4, rank_to: 10, tokens: 2_000_000 },
				],
				entries: rows,
			}),
		);
	}
	if (isAdminToken && req.url === '/api/admin/waitlist/campaigns') {
		if (req.method === 'POST') {
			let body = '';
			req.on('data', (chunk) => (body += chunk));
			req.on('end', () => {
				const draft = JSON.parse(body || '{}');
				const created = {
					id: `camp-${stubReferralState.campaigns.length + 1}`,
					wave: stubReferralState.campaigns.length + 1,
					subject: draft.subject || '',
					body: draft.body || '',
					action_label: draft.action_label || '',
					action_url: draft.action_url || '',
					sender: draft.sender === 'ceo' ? 'ceo' : 'nomi',
					audience: draft.audience || {},
					status: 'draft',
					created_at: '2026-12-18T09:00:00Z',
					sent_at: null,
					queued: 0,
					sent: 0,
					failed: 0,
					unsubscribed: 0,
					reach: 120,
				};
				stubReferralState.campaigns.unshift(created);
				res.writeHead(201, { 'content-type': 'application/json' }).end(JSON.stringify(created));
			});
			return;
		}
		return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(stubReferralState.campaigns));
	}
	if (isAdminToken && req.url?.startsWith('/api/admin/analytics/')) {
		const parsed = new URL(req.url, 'http://stub');
		const range = parsed.searchParams.get('range') || '30d';
		const viewport = parsed.searchParams.get('viewport') || 'all';
		const section = parsed.searchParams.get('section') || 'overview';
		if (authHeader === 'Bearer e2e-admin-error') {
			return res
				.writeHead(502, { 'content-type': 'application/json' })
				.end(JSON.stringify({ error: 'upstream_timeout' }));
		}
		if (parsed.pathname === '/api/admin/analytics/export') {
			return res
				.writeHead(200, {
					'content-type': 'text/csv; charset=utf-8',
					'content-disposition': `attachment; filename="nomi-analytics-${section}-${range}.csv"`,
				})
				.end(`section,range,viewport,metric,value\n${section},${range},${viewport},dau,48\n`);
		}
		const empty = authHeader === 'Bearer e2e-admin-empty';
		const sendJson = (payload) =>
			res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(payload));
		if (parsed.pathname === '/api/admin/analytics/overview') {
			if (empty) {
				return sendJson({
					range,
					viewport,
					kpis: { dau: 0, wau: 0, mau: 0, stickiness_pct: 0, home_to_prompt_pct: 0, reply_completion_pct: 0, positive_feedback_pct: null, total_prompts: 0, total_replies: 0, shares_created: 0, shared_views: 0 },
					daily: [],
					funnel: [
						{ step: 'home_visit', users: 0, pct: 0 },
						{ step: 'prompt_sent', users: 0, pct: 0 },
						{ step: 'reply_completed', users: 0, pct: 0 },
						{ step: 'returned_d7', users: 0, pct: 0 },
					],
				});
			}
			const mult = range === '7d' ? 1 : range === '90d' ? 3 : 2;
			return sendJson({
				range,
				viewport,
				kpis: {
					dau: 48 * mult,
					wau: 162 * mult,
					mau: 390 * mult,
					stickiness_pct: 24.6,
					home_to_prompt_pct: 68.4,
					reply_completion_pct: 96.2,
					positive_feedback_pct: 89.5,
					total_prompts: 1840 * mult,
					total_replies: 1770 * mult,
					shares_created: 42 * mult,
					shared_views: 518 * mult,
				},
				daily: [
					{ date: '2026-12-11', active_users: 34, prompts: 210, replies: 204, errors: 3 },
					{ date: '2026-12-12', active_users: 41, prompts: 256, replies: 249, errors: 2 },
					{ date: '2026-12-13', active_users: 38, prompts: 242, replies: 235, errors: 4 },
					{ date: '2026-12-14', active_users: 46, prompts: 288, replies: 279, errors: 1 },
					{ date: '2026-12-15', active_users: 52, prompts: 318, replies: 309, errors: 2 },
					{ date: '2026-12-16', active_users: 49, prompts: 294, replies: 282, errors: 3 },
					{ date: '2026-12-17', active_users: 48, prompts: 232, replies: 212, errors: 1 },
				],
				funnel: [
					{ step: 'home_visit', users: 390, pct: 100 },
					{ step: 'prompt_sent', users: 267, pct: 68.5 },
					{ step: 'reply_completed', users: 259, pct: 66.4 },
					{ step: 'returned_d7', users: 142, pct: 36.4 },
				],
			});
		}
		if (parsed.pathname === '/api/admin/analytics/home') {
			if (empty) {
				return sendJson({
					range,
					viewport,
					entry_points: [],
					composer_modes: [],
					top_starters: [],
					community_actions: [],
					palette: { opens: 0, selections: 0, zero_result_pct: 0 },
					custom_crew_funnel: { opened: 0, step1_done: 0, created: 0, abandoned_pct: 0 },
					viewport_split: [],
				});
			}
			return sendJson({
				range,
				viewport,
				entry_points: [
					{ key: 'composer', count: 520, share_pct: 54.2 },
					{ key: 'starter', count: 230, share_pct: 24.0 },
					{ key: 'community', count: 128, share_pct: 13.3 },
					{ key: 'continue', count: 82, share_pct: 8.5 },
				],
				composer_modes: [
					{ key: 'app', count: 312, share_pct: 46.6 },
					{ key: 'chat', count: 264, share_pct: 39.4 },
					{ key: 'deck', count: 94, share_pct: 14.0 },
				],
				top_starters: [
					{ starter_key: 'pos_qris', agent: 'Koda', clicks: 118 },
					{ starter_key: 'bca_recap', agent: 'Dana', clicks: 76 },
					{ starter_key: 'pitch_deck', agent: 'Sora', clicks: 36 },
				],
				community_actions: [
					{ key: 'remix', count: 74, share_pct: 57.8 },
					{ key: 'filter', count: 36, share_pct: 28.1 },
					{ key: 'preview', count: 18, share_pct: 14.1 },
				],
				palette: { opens: 194, selections: 162, zero_result_pct: 11.4 },
				custom_crew_funnel: { opened: 92, step1_done: 68, created: 51, abandoned_pct: 44.6 },
				viewport_split: [
					{ viewport: 'desktop', visits: 640, submits: 432 },
					{ viewport: 'mobile', visits: 410, submits: 216 },
					{ viewport: 'tablet', visits: 68, submits: 42 },
				],
			});
		}
		if (parsed.pathname === '/api/admin/analytics/chat') {
			if (empty) {
				return sendJson({
					range,
					viewport,
					thread_mix: { dm_sessions: 0, group_sessions: 0, project_sessions: 0, avg_turns_per_session: 0 },
					crew_leaderboard: [],
					feature_adoption: { mentions: 0, voice_sends: 0, attachments: 0, vision_switches: 0, made_files_ready: 0, made_files_downloaded: 0, plans_started: 0, approvals_approved: 0, approvals_denied: 0, regenerates: 0, model_switches: 0 },
					feedback_reasons: [],
					attachment_issues: [],
					shares: { created: 0, masked_pct: 0, files_open_pct: 0, total_views: 0, open_reports: 0 },
				});
			}
			return sendJson({
				range,
				viewport,
				thread_mix: { dm_sessions: 342, group_sessions: 118, project_sessions: 84, avg_turns_per_session: 6.4 },
				crew_leaderboard: [
					{ agent_type: 'coding', name: 'Koda', is_custom: false, turns: 640, unique_users: 148, group_turns: 112, positive_pct: 91.4, stop_pct: 3.1, error_pct: 1.2 },
					{ agent_type: 'money', name: 'Dana', is_custom: false, turns: 412, unique_users: 119, group_turns: 88, positive_pct: 94.2, stop_pct: 1.8, error_pct: 0.5 },
					{ agent_type: 'design', name: 'Sora', is_custom: false, turns: 286, unique_users: 94, group_turns: 64, positive_pct: 88.0, stop_pct: 2.4, error_pct: 1.4 },
					{ agent_type: 'dyn_barista', name: 'Kasir Kopi', is_custom: true, turns: 96, unique_users: 18, group_turns: 22, positive_pct: 96.0, stop_pct: 1.0, error_pct: 0.0 },
				],
				feature_adoption: {
					mentions: 244,
					voice_sends: 138,
					attachments: 312,
					vision_switches: 28,
					made_files_ready: 86,
					made_files_downloaded: 64,
					plans_started: 72,
					approvals_approved: 114,
					approvals_denied: 9,
					regenerates: 58,
					model_switches: 21,
				},
				feedback_reasons: [
					{ key: 'wrong_crew', count: 14, share_pct: 38.9 },
					{ key: 'too_long', count: 11, share_pct: 30.6 },
					{ key: 'inaccurate', count: 7, share_pct: 19.4 },
					{ key: 'wrong_memory', count: 4, share_pct: 11.1 },
				],
				attachment_issues: [
					{ diagnostic: 'vision_blocked', count: 32, recovered_count: 28 },
					{ diagnostic: 'locked', count: 9, recovered_count: 2 },
				],
				shares: { created: 42, masked_pct: 85.7, files_open_pct: 31.0, total_views: 518, open_reports: 1 },
			});
		}
	}
	res.writeHead(404).end();
});

const wss = new WebSocketServer({ noServer: true });
server.on('upgrade', (request, socket, head) => {
	if (request.url !== '/api/me/activity/ws' || request.headers.authorization !== 'Bearer e2e-token') {
		socket.end('HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n');
		return;
	}
	wss.handleUpgrade(request, socket, head, (ws) => ws.send(JSON.stringify({ kind: 'Hello' })));
});

server.listen(port, '127.0.0.1', () => console.log(`stub API on http://127.0.0.1:${port}`));
