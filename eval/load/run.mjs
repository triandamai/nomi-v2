import { execFileSync, spawn } from 'node:child_process';
import { mkdtempSync, openSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { NomiEvalClient } from '../lib/client.mjs';
import { at, judge } from './judge.mjs';
import { startSlowModel } from './slow-llm.mjs';

const { values: given } = parseArgs({
	options: {
		agents: { type: 'string', default: '50' },
		servers: { type: 'string', default: '3' },
		'per-server': { type: 'string', default: '40' },
		'kill-after': { type: 'string', default: '20' },
		'refuse-after': { type: 'string', default: '35' },
		'refuse-for': { type: 'string', default: '20' },
		minutes: { type: 'string', default: '6' },
		port: { type: 'string', default: '8099' },
		bin: { type: 'string', default: fileURLToPath(new URL('../../backend/target/debug', import.meta.url)) },
	},
});
const agents = Number(given.agents);
const SPREAD_MS = 8000;
const seconds = (name) => Number(given[name]) * 1000;
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

if (!process.env.LOAD_DATABASE_URL) throw new Error('LOAD_DATABASE_URL must be an empty database made for this run');
const [psql, ...psqlArgs] = (process.env.EVAL_PSQL || `psql ${process.env.LOAD_DATABASE_URL}`).split(' ');

const folder = mkdtempSync(join(tmpdir(), 'nomi-load-'));
const model = await startSlowModel();
const address = `127.0.0.1:${given.port}`;
const env = {
	PATH: process.env.PATH,
	HOME: folder,
	DATABASE_URL: process.env.LOAD_DATABASE_URL,
	DATABASE_MAX_CONNECTIONS: process.env.DATABASE_MAX_CONNECTIONS ?? '40',
	JWT_SECRET: 'load-test-only',
	SETTINGS_ENCRYPTION_KEY: '0'.repeat(64),
	LLM_PROVIDER: 'openai',
	LLM_API_KEY: 'mock',
	LLM_MODEL_ID: 'mock',
	LLM_BASE_URL: `${model.url}/v1`,
	EMBEDDING_PROVIDER: 'fake',
	AUTH_EMAIL_CODES: 'off',
	MQTT_BROKER_HOST: process.env.MQTT_BROKER_HOST ?? '127.0.0.1',
	MQTT_BROKER_PORT: process.env.MQTT_BROKER_PORT ?? '1883',
	NEW_PROJECT_BUILD_ORDER: 'build_first',
	BUILD_CONCURRENCY: given['per-server'],
	LISTEN_ADDR: address,
	RUST_LOG: process.env.RUST_LOG ?? 'warn',
};

const running = new Set();
function start(name, program, extra = {}) {
	const log = openSync(join(folder, `${name}.log`), 'a');
	const child = spawn(resolve(given.bin, program), { cwd: folder, env: { ...env, ...extra }, stdio: ['ignore', log, log] });
	running.add(child);
	child.on('exit', () => running.delete(child));
	return child;
}
const stopAll = () => {
	for (const child of running) child.kill('SIGKILL');
};
process.on('exit', stopAll);
process.on('SIGINT', () => process.exit(130));

async function inGroups(items, size, work) {
	const left = [...items];
	await Promise.all(Array.from({ length: size }, async () => {
		while (left.length > 0) await work(left.shift());
	}));
}

start('web', 'nomi-orchestrator', { RUN_WORKER_INLINE: 'false' });
const admin = new NomiEvalClient(`http://${address}`);
await admin.waitForHealth(60_000);
const runsNomi = { email: 'admin@load.test', password: 'load-test-password' };
await admin.registerAdmin(runsNomi);
execFileSync(psql, [...psqlArgs, '-c', `UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = '${runsNomi.email}')`], { stdio: 'ignore' });
await admin.signIn(runsNomi);
const crews = Array.from({ length: Number(given.servers) }, (_, index) => start(`crew-${index + 1}`, 'worker'));

const people = Array.from({ length: agents }, (_, index) => ({ id: `agent-${index + 1}`, client: new NomiEvalClient(`http://${address}`), seconds: null }));
await inGroups(people, 8, async (person) => {
	await person.client.registerAdmin({ email: `${person.id}@load.test`, password: 'load-test-password', orgName: person.id });
	Object.assign(person, await person.client.createProject());
});
console.log(`${agents} people signed up. Everyone asks for an app within ${SPREAD_MS / 1000} seconds.`);

const began = Date.now();
const asking = Promise.all(
	people.map(async (person, index) => {
		await sleep((SPREAD_MS / agents) * index);
		await person.client.sendMessage(person.sessionId, 'Buat kasir untuk warung kopi, dengan laporan harian.');
	}),
);

const opens = [];
const waits = [];
let atOnce = 0;
let killed = false;
let done = false;

const killing = sleep(seconds('kill-after')).then(() => {
	killed = crews[0].kill('SIGKILL');
	console.log(`${Math.round((Date.now() - began) / 1000)} s: killed one of ${crews.length} crew servers`);
});
const refusing = sleep(seconds('refuse-after')).then(() => {
	model.block(seconds('refuse-for'));
	console.log(`${Math.round((Date.now() - began) / 1000)} s: the AI provider refuses every call for ${given['refuse-for']} s`);
});

async function openAPage() {
	const { client, projectId, sessionId } = people[Math.floor(Math.random() * people.length)];
	const started = performance.now();
	await Promise.all([client.getProject(projectId), client.listMessages(sessionId), client.listAgentActivity(sessionId), client.request(`/api/projects/${projectId}/sandbox`)]);
	opens.push(performance.now() - started);
}
const opening = (async () => {
	while (!done) await Promise.all([openAPage().catch(() => opens.push(Infinity)), sleep(250)]);
})();
const looking = (async () => {
	while (!done) {
		const [dashboard, now] = await Promise.all([admin.request('/api/admin/dashboard'), admin.request('/api/admin/metrics')]);
		atOnce = Math.max(atOnce, dashboard.json.running_agents);
		waits.push(...now.json.waiting.map((lane) => lane.longest_seconds));
		await sleep(1000);
	}
})();

const deadline = began + seconds('minutes') * 60;
const nobodyStarted = () => Date.now() - began > 30_000 && model.stats().calls === 0;
while (people.some((person) => person.seconds === null) && Date.now() < deadline && !nobodyStarted()) {
	await sleep(1000);
	await inGroups(people.filter((person) => person.seconds === null), 10, async (person) => {
		if ((await person.client.getProject(person.projectId)).status === 'ready') person.seconds = Math.round((Date.now() - began) / 1000);
	});
}
done = true;
await Promise.all([asking, opening, looking, killing, refusing]);

const { refused } = model.stats();
const times = people.map((person) => person.seconds).filter((time) => time !== null);
const problems = judge({ agents, builds: people, opens, atOnce, killed, refused });
console.log([
	'',
	`Builds finished      ${times.length} of ${agents}, half in ${at(0.5, times)} s, the slowest in ${at(1, times)} s`,
	`At the same time     ${atOnce}`,
	`Opening a page       ${opens.length} times, half in ${Math.round(at(0.5, opens))} ms, 95 of 100 in ${Math.round(at(0.95, opens))} ms`,
	`Waiting for a server ${Math.max(0, ...waits)} s at most`,
	`Refused calls        ${refused}`,
	`Logs                 ${folder}`,
	'',
	...(problems.length === 0 ? ['PASSED'] : ['FAILED', ...problems.map((problem) => `- ${problem}`)]),
].join('\n'));
await model.close();
process.exit(problems.length === 0 ? 0 : 1);
