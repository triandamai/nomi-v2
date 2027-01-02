import { m } from '$lib/paraglide/messages';
import { agentName } from './agents';
import type { BuildEntry, DeploymentEntry, SandboxEntry, SandboxPhase, TurnEntry, TurnProblem } from './api';
import { full } from './format';
import { phaseLabel } from './projects';

// Admin → Observability: each kind of log entry as the one kind of line the four pages show.

export type LogRow = {
	id: string;
	title: string;
	state: { kind: 'go' | 'no-go' | 'neutral'; label: string };
	/** What it was, on the line itself. */
	about: string;
	at: string;
	took: string | null;
	facts: { label: string; value: string }[];
	/** Why it went wrong (or was slow), in the words it was reported in. */
	reasons: { title: string; text: string }[];
	output: string | null;
};

const UNITS = [
	['day', 86_400],
	['hour', 3_600],
	['minute', 60],
	['second', 1],
] as const;

/** "1m 35s", "2h 22m": the two largest units. */
export function duration(seconds: number, language: string): string {
	const write = (value: number, unit: string) => new Intl.NumberFormat(language === 'id' ? 'id-ID' : 'en-US', { style: 'unit', unit, unitDisplay: 'narrow' }).format(value);
	const whole = Math.max(0, Math.round(seconds));
	const first = UNITS.findIndex(([, size]) => whole >= size);
	if (first < 0) return write(0, 'second');
	const [unit, size] = UNITS[first];
	const next = UNITS[first + 1];
	const rest = next ? Math.floor((whole % size) / next[1]) : 0;
	return [write(Math.floor(whole / size), unit), rest > 0 && next ? write(rest, next[0]) : ''].filter(Boolean).join(' ');
}

const took = (seconds: number | null, language: string) => (seconds === null ? null : duration(seconds, language));

const facts = (...pairs: [() => string, string | null | undefined][]) => pairs.flatMap(([label, value]) => (value ? [{ label: label(), value }] : []));

const reported = (error: string | null) => (error ? [{ title: m.admin_logs_error(), text: error }] : []);

const PROVIDERS: Record<string, string> = { fly: 'Fly.io', cloud_run: 'Google Cloud Run', cloudflare: 'Cloudflare', shipyard: 'Shipyard', boat: 'Boat', nirvana: 'Nirvana', sandbox: 'Sandbox', browser: 'Browser' };
const providerName = (name: string | null) => (name ? (PROVIDERS[name] ?? name) : null);

const PHASES: Record<string, SandboxPhase> = { none: 'idle', creating: 'waking', starting: 'waking', running: 'running', stopping: 'stopping', stopped: 'stopped', error: 'error' };
const stateLabel = (state: string) => (PHASES[state] ? phaseLabel(PHASES[state]) : state);

const STATUS: Record<string, [LogRow['state']['kind'], () => string]> = {
	pending: ['neutral', m.admin_logs_waiting],
	processing: ['neutral', m.admin_logs_running],
	running: ['neutral', m.admin_logs_running],
	completed: ['go', m.admin_logs_done],
	done: ['go', m.admin_logs_done],
	succeeded: ['go', m.admin_logs_live],
	failed: ['no-go', m.admin_logs_status_failed],
	timed_out: ['no-go', m.admin_logs_timed_out],
	cancelled: ['neutral', m.admin_logs_cancelled],
};

function statusOf(status: string): LogRow['state'] {
	const known = STATUS[status];
	return known ? { kind: known[0], label: known[1]() } : { kind: 'neutral', label: status };
}

/** What a sandbox last changed to, for the list of projects. */
export const sandboxState = (state: string): LogRow['state'] => ({ kind: state === 'error' ? 'no-go' : state === 'running' ? 'go' : 'neutral', label: stateLabel(state) });

export function sandboxRow(entry: SandboxEntry, language: string): LogRow {
	const attempt = entry.error !== null && entry.state === entry.from_state && entry.attempts > 0;
	const label = attempt ? m.admin_logs_attempt({ count: full(entry.attempts, language) }) : stateLabel(entry.state);
	return {
		id: String(entry.id),
		title: entry.project_name,
		state: { kind: entry.error || entry.state === 'error' ? 'no-go' : entry.state === 'running' ? 'go' : 'neutral', label },
		about: attempt ? stateLabel(entry.state) : m.admin_logs_was({ state: stateLabel(entry.from_state) }),
		at: entry.created_at,
		took: null,
		facts: facts([m.admin_logs_f_owner, entry.owner_email], [m.admin_logs_f_provider, providerName(entry.provider)], [m.admin_logs_f_sandbox, entry.sandbox_id], [m.admin_logs_f_project, entry.project_id]),
		reasons: reported(entry.error),
		output: null,
	};
}

const PROBLEMS: Record<TurnProblem['kind'], () => string> = { no_answer: m.admin_logs_no_answer, cut_off: m.admin_logs_cut_off, hand_off: m.admin_logs_hand_off, retried: m.admin_logs_retried };
const QUEUES: Record<string, () => string> = { chat: m.admin_logs_q_chat, build: m.admin_logs_q_build, background: m.admin_logs_q_background, approval: m.admin_logs_q_approval };

export function turnRow(entry: TurnEntry, language: string): LogRow {
	const wrong = entry.problems.find((problem) => problem.kind !== 'retried');
	const crew = entry.crew.map((type) => agentName(type, type)).join(', ');
	return {
		id: entry.id,
		title: entry.project_name ?? entry.person_email ?? m.admin_logs_chat(),
		state: entry.status === 'completed' && wrong ? { kind: 'no-go', label: PROBLEMS[wrong.kind]() } : statusOf(entry.status),
		about: [crew, entry.project_name ? entry.person_email : null].filter(Boolean).join(', ') || m.admin_logs_unknown(),
		at: entry.created_at,
		took: took(entry.ran_seconds, language),
		facts: facts(
			[m.admin_logs_f_person, entry.person_email],
			[m.admin_logs_f_queue, QUEUES[entry.lane]?.() ?? entry.lane],
			[m.admin_logs_f_waited, duration(entry.waited_seconds, language)],
			[m.admin_logs_f_worked, took(entry.ran_seconds, language)],
			[m.admin_logs_f_attempts, full(entry.attempts, language)],
			[m.admin_logs_f_id, entry.id],
		),
		reasons: [
			...reported(entry.error),
			...entry.problems.map((problem) => ({ title: `${PROBLEMS[problem.kind]()}: ${[agentName(problem.agent, problem.agent), problem.model].filter(Boolean).join(', ')}`, text: problem.detail })),
		],
		output: null,
	};
}

export function buildRow(entry: BuildEntry, language: string): LogRow {
	return {
		id: entry.id,
		title: entry.project_name,
		state: statusOf(entry.status),
		about: entry.kind === 'publish' ? m.admin_logs_publish_build() : (entry.command ?? m.admin_logs_unknown()),
		at: entry.created_at,
		took: took(entry.seconds, language),
		facts: facts([m.admin_logs_f_owner, entry.owner_email], [m.admin_logs_f_runner, providerName(entry.runner)], [m.admin_logs_f_exit, entry.exit_code === null ? null : String(entry.exit_code)], [m.admin_logs_f_id, entry.id]),
		reasons: reported(entry.error),
		output: entry.output,
	};
}

export function deploymentRow(entry: DeploymentEntry, language: string): LogRow {
	return {
		id: entry.id,
		title: entry.project_name,
		state: statusOf(entry.status),
		about: [providerName(entry.provider), entry.environment, entry.rollback ? m.admin_logs_rollback() : null].filter(Boolean).join(', '),
		at: entry.created_at,
		took: took(entry.seconds, language),
		facts: facts(
			[m.admin_logs_f_owner, entry.owner_email],
			[m.admin_logs_f_version, entry.version === null ? null : String(entry.version)],
			[m.admin_logs_f_address, entry.url],
			[m.admin_logs_f_stopped, [entry.phase, entry.step].filter(Boolean).join(', ')],
			[m.admin_logs_f_id, entry.id],
		),
		reasons: reported(entry.error),
		output: entry.output,
	};
}

/** A line on one project's own page: it leads with what happened, without the project and owner the page already names. */
export function inProject(row: LogRow): LogRow {
	const repeats: string[] = [m.admin_logs_f_owner(), m.admin_logs_f_project()];
	return { ...row, title: row.about, about: '', facts: row.facts.filter((fact) => !repeats.includes(fact.label)) };
}
