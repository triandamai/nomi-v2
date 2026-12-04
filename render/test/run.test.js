import { test } from 'node:test';
import assert from 'node:assert/strict';
import { jobEnv, jobUser, run } from '../src/run.js';

test('a job program gets an environment of its own, never the service’s', () => {
	const env = jobEnv('/jobs/1', { CARGO_HOME: '/jobs/1/.cargo' }, { RENDER_TOKEN: 'secret', JOB_PATH: '/opt/bin', JOB_RUSTUP_HOME: '/opt/rustup', AWS_SECRET_ACCESS_KEY: 'x' });
	assert.deepEqual(env, { PATH: '/opt/bin', HOME: '/jobs/1', LANG: 'C.UTF-8', TMPDIR: '/jobs/1', RUSTUP_HOME: '/opt/rustup', CARGO_HOME: '/jobs/1/.cargo' });
});

test('job programs run as the job user only when the service is told who that is', () => {
	assert.deepEqual(jobUser({ JOB_UID: '1001', JOB_GID: '1001' }), { uid: 1001, gid: 1001 });
	assert.equal(jobUser({}), null);
	assert.equal(jobUser({ JOB_UID: 'root', JOB_GID: '0' }), null);
});

test('a program that runs too long is stopped, with everything it started', async () => {
	const started = Date.now();
	const out = await run('sh', ['-c', 'sleep 30 & sleep 30'], { cwd: '/', env: { PATH: '/usr/bin:/bin' }, timeoutMs: 300 });
	assert.equal(out.timedOut, true);
	assert.equal(out.code, null);
	assert.ok(Date.now() - started < 5000);
});

test('a program’s output and exit code come back', async () => {
	const out = await run('sh', ['-c', 'echo made; echo oops >&2; exit 3'], { cwd: '/', env: { PATH: '/usr/bin:/bin' }, timeoutMs: 5000 });
	assert.deepEqual([out.code, out.stdout.trim(), out.stderr.trim()], [3, 'made', 'oops']);
});
