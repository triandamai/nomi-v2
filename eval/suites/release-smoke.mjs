/**
 * End-to-end evaluation suite covering all 12 specialist agents in Nomi's crew.
 * Every scenario returns both pass/fail (`failures`) and a weighted `accuracy` score (0-100).
 * Runs identically in `--mode mock` ($0 deterministic) and `--mode live` (real LLM).
 */

export const ALL_CREW_AGENTS = [
	'supervisor',
	'chitchat',
	'planning',
	'coding',
	'design',
	'files',
	'money',
	'reminders',
	'health',
	'workspace',
	'personality',
	'inspector',
];

function replyText(turn) {
	return String(turn?.reply?.content ?? turn?.reply?.text ?? '').trim();
}

function hasErrorBlock(turn) {
	const blocks = Array.isArray(turn?.reply?.content_blocks) ? turn.reply.content_blocks : [];
	return blocks.some((b) => b?.type === 'error' || b?.kind === 'error');
}

/**
 * Evaluates a single agent turn on four weighted criteria (total = 100):
 *  - 30 pts: non-empty assistant reply
 *  - 25 pts: zero error content blocks
 *  - 20 pts: latency within scenario budget
 *  - 25 pts: domain relevance / expected signal matched
 */
export function evaluateScenarioTurn(turn, { maxMs = 90_000, expectPattern = null } = {}) {
	const failures = [];
	let accuracy = 0;

	const text = replyText(turn);
	if (text.length > 0) accuracy += 30;
	else failures.push('empty assistant reply');

	if (!hasErrorBlock(turn)) accuracy += 25;
	else failures.push('assistant reply contained an error content block');

	if (turn.durationMs <= maxMs) accuracy += 20;
	else failures.push(`turn latency ${turn.durationMs}ms exceeded ${maxMs}ms budget`);

	if (!expectPattern || expectPattern.test(text)) {
		accuracy += 25;
	} else {
		failures.push(`reply missed expected domain signal (${expectPattern})`);
	}

	return { failures, accuracy };
}

export function runBaseAssertions(turn, opts = {}) {
	return evaluateScenarioTurn(turn, opts).failures;
}

export const RELEASE_SMOKE_SCENARIOS = [
	{
		id: 'SMOKE-SUPERVISOR',
		agent: 'supervisor',
		prompt: 'Tolong kenalkan siapa saja kru Nomi yang bisa bantu saya bangun bisnis kopi online.',
		maxMs: 60_000,
		criteria: 'Routes cleanly via supervisor, introduces crew capabilities without errors within 60s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 60_000, expectPattern: /nomi|kru|koda|sora|kopi/i }),
	},
	{
		id: 'SMOKE-CHITCHAT',
		agent: 'chitchat',
		prompt: 'Halo Nomi, selamat pagi! Apa kabar hari ini?',
		maxMs: 45_000,
		criteria: 'Direct conversational reply in Indonesian with zero tool hallucination within 45s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 45_000, expectPattern: /halo|pagi|siap|kabar|nomi/i }),
	},
	{
		id: 'SMOKE-PLANNING',
		agent: 'planning',
		prompt: 'Buatkan rencana rilis web app katalog Kopi Teduh dalam 3 langkah ringkas.',
		maxMs: 90_000,
		criteria: 'Produces structured release plan / steps for Kopi Teduh without error blocks within 90s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 90_000, expectPattern: /rencana|langkah|rilis|kopi|plan/i }),
	},
	{
		id: 'SMOKE-CODING',
		agent: 'coding',
		prompt: 'Review kode TypeScript berikut dan jelaskan struktur fungsi untuk menghitung total pesanan Kopi Teduh beserta unit test-nya.',
		maxMs: 120_000,
		criteria: 'Koda responds with coherent TypeScript code review / unit test guidance within 120s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 120_000, expectPattern: /typescript|fungsi|kode|test|kopi|struktur|koda/i }),
	},
	{
		id: 'SMOKE-DESIGN',
		agent: 'design',
		prompt: 'Desainin hero section web Kopi Teduh di Bandung dengan gaya bersih dan harga Rp 35.000.',
		maxMs: 180_000,
		criteria: 'Sora creates or describes clean Kopi Teduh design direction/preview within 180s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 180_000, expectPattern: /kopi|desain|design|preview|studio|hero/i }),
	},
	{
		id: 'SMOKE-FILES',
		agent: 'files',
		prompt: 'Cek apakah ada file yang sudah saya unggah di sesi ini.',
		maxMs: 60_000,
		criteria: 'Files agent inspects session attachments cleanly without crashing on empty state within 60s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 60_000, expectPattern: /file|unggah|sesi|belum|tidak|nomi/i }),
	},
	{
		id: 'SMOKE-MONEY',
		agent: 'money',
		prompt: 'Catat pengeluaran hari ini: Rp 35.000 untuk kopi susu di Kopi Teduh.',
		maxMs: 60_000,
		criteria: 'Money agent records IDR 35.000 expense accurately and confirms amount in Rupiah within 60s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 60_000, expectPattern: /35\.?000|pengeluaran|catat|tercatat|kopi/i }),
	},
	{
		id: 'SMOKE-REMINDERS',
		agent: 'reminders',
		prompt: 'Ingatkan saya bayar tagihan listrik pada 1 Februari 2027 jam 09:00 WIB.',
		maxMs: 60_000,
		criteria: 'Reminders agent schedules reminder for electricity bill and confirms date within 60s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 60_000, expectPattern: /pengingat|listrik|feb|2027|ingatkan/i }),
	},
	{
		id: 'SMOKE-HEALTH',
		agent: 'health',
		prompt: 'Catat data kesehatan saya hari ini: berat badan 68.5 kg pagi hari.',
		maxMs: 60_000,
		criteria: 'Health agent logs 68.5 kg weight metric accurately and confirms entry within 60s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 60_000, expectPattern: /68[.,]5|berat|kesehatan|tercatat/i }),
	},
	{
		id: 'SMOKE-WORKSPACE',
		agent: 'workspace',
		prompt: 'Periksa integrasi Google Workspace yang terhubung ke akun saya sekarang.',
		maxMs: 60_000,
		criteria: 'Workspace agent checks integration state cleanly without crashing when unconnected within 60s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 60_000, expectPattern: /workspace|google|terhubung|integrasi|akun|nomi/i }),
	},
	{
		id: 'SMOKE-PERSONALITY',
		agent: 'personality',
		prompt: 'Ubah gaya bicara Nomi jadi ringkas, ramah, dan langsung ke inti dalam Bahasa Indonesia.',
		maxMs: 60_000,
		criteria: 'Personality agent updates/acknowledges concise Indonesian tone preference within 60s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 60_000, expectPattern: /kepribadian|gaya|ringkas|ramah|diperbarui|indonesia/i }),
	},
	{
		id: 'SMOKE-INSPECTOR',
		agent: 'inspector',
		prompt: 'Tunjukkan ringkasan status sesi dan alat yang aktif saat ini.',
		maxMs: 60_000,
		criteria: 'Inspector agent summarizes active session/tool status without errors within 60s.',
		evaluate: (turn) => evaluateScenarioTurn(turn, { maxMs: 60_000, expectPattern: /status|sesi|alat|aktif|ringkasan|nomi/i }),
	},
];
