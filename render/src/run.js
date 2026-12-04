// Running a job's programs (Chromium, cargo, the video) apart from the service. In the image the
// service runs as root and every job program as the unprivileged `job` user (JOB_UID, JOB_GID), with
// an environment built here from nothing, so it never sees the service's token. After each job every
// `job` process is killed, so nothing a job started can wait for the next one. Without JOB_UID (on a
// developer's machine) programs run as the service does.
import { spawn } from 'node:child_process';

export class RenderError extends Error {
	/** @param {string} message what went wrong, in plain words @param {string} [log] the program's own output */
	constructor(message, log = '') {
		super(message);
		this.log = log;
	}
}

const number = (value) => (value && /^\d+$/.test(value) ? Number(value) : undefined);

/** The user job programs run as, when the service can switch to it. */
export function jobUser(env = process.env) {
	const uid = number(env.JOB_UID);
	const gid = number(env.JOB_GID);
	return uid === undefined || gid === undefined ? null : { uid, gid };
}

/**
 * The whole environment a job program gets: a path to its tools, a home in the job's folder and the
 * Rust toolchain's places, never anything of the service's own.
 */
export function jobEnv(home, extra = {}, env = process.env) {
	const out = { PATH: env.JOB_PATH || '/usr/local/cargo/bin:/usr/local/bin:/usr/bin:/bin', HOME: home, LANG: 'C.UTF-8', TMPDIR: home };
	if (env.JOB_RUSTUP_HOME) out.RUSTUP_HOME = env.JOB_RUSTUP_HOME;
	return { ...out, ...extra };
}

const KEEP = 64 * 1024;
const tail = (text) => (text.length > KEEP ? text.slice(-KEEP) : text);

/**
 * Runs `command` as the job user and waits for it, killing it and everything it started after
 * `timeoutMs`. Resolves with the exit code (null when killed) and the ends of its output.
 */
export function run(command, args, { cwd, env, timeoutMs, user = jobUser() }) {
	return new Promise((resolve, reject) => {
		const child = spawn(command, args, { cwd, env, detached: true, stdio: ['ignore', 'pipe', 'pipe'], ...(user ?? {}) });
		let stdout = '';
		let stderr = '';
		let timedOut = false;
		child.stdout.on('data', (chunk) => (stdout = tail(stdout + chunk)));
		child.stderr.on('data', (chunk) => (stderr = tail(stderr + chunk)));
		const timer = setTimeout(() => {
			timedOut = true;
			killGroup(child.pid);
		}, timeoutMs);
		child.on('error', (error) => {
			clearTimeout(timer);
			reject(error);
		});
		child.on('close', (code) => {
			clearTimeout(timer);
			resolve({ code: timedOut ? null : code, timedOut, stdout, stderr });
		});
	});
}

function killGroup(pid) {
	try {
		process.kill(-pid, 'SIGKILL');
	} catch {
		// Already gone.
	}
}

/** Kills every process the job user still has, once a job is over. */
export async function killJobProcesses(user = jobUser()) {
	if (!user) return;
	await new Promise((resolve) => {
		const child = spawn('pkill', ['-KILL', '-u', String(user.uid)], { stdio: 'ignore' });
		child.on('error', resolve);
		child.on('close', resolve);
	});
}
