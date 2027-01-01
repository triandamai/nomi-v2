import { describe, expect, it } from 'vitest';
import type { BuildEntry, DeploymentEntry, SandboxEntry, TurnEntry } from './api';
import { buildRow, deploymentRow, duration, inProject, sandboxRow, turnRow } from './logs';

const at = '2026-12-29T07:31:00Z';
const project = { project_id: 'p1', project_name: 'roti-pagi', owner_email: 'budi@kopi.test' };

const sandbox = (over: Partial<SandboxEntry> = {}): SandboxEntry => ({ id: 7, ...project, provider: 'fly', sandbox_id: 'box-1', from_state: 'starting', state: 'running', attempts: 0, error: null, created_at: at, ...over });
const turn = (over: Partial<TurnEntry> = {}): TurnEntry => ({ id: 't1', lane: 'build', project_id: 'p1', project_name: 'roti-pagi', person_email: 'budi@kopi.test', crew: ['coding'], status: 'completed', attempts: 1, waited_seconds: 2, ran_seconds: 95, error: null, problems: [], created_at: at, ...over });
const build = (over: Partial<BuildEntry> = {}): BuildEntry => ({ id: 'b1', kind: 'command', ...project, command: 'npm run build', runner: 'sandbox', status: 'done', exit_code: 0, seconds: 12, error: null, output: 'ok', created_at: at, ...over });
const deployment = (over: Partial<DeploymentEntry> = {}): DeploymentEntry => ({ id: 'd1', ...project, environment: 'production', provider: 'cloud_run', status: 'succeeded', url: 'https://roti.test', version: 3, rollback: false, seconds: 90, phase: null, step: null, error: null, output: null, created_at: at, ...over });

describe('duration', () => {
	it('reads in the two largest units', () => {
		expect(duration(0, 'en')).toBe('0s');
		expect(duration(95, 'en')).toBe('1m 35s');
		expect(duration(120, 'en')).toBe('2m');
		expect(duration(8520, 'en')).toBe('2h 22m');
	});
});

describe('a turn', () => {
	it('that answered is done, with who worked on it and for how long', () => {
		const row = turnRow(turn(), 'en');
		expect(row.state).toEqual({ kind: 'go', label: 'Done' });
		expect(row.title).toBe('roti-pagi');
		expect(row.about).toContain('Koda');
		expect(row.took).toBe('1m 35s');
		expect(row.reasons).toEqual([]);
	});

	it('that only apologised is a problem although it completed', () => {
		const row = turnRow(turn({ problems: [{ kind: 'no_answer', agent: 'coding', model: 'some-model', detail: 'The model wrote only thinking.' }] }), 'en');
		expect(row.state).toEqual({ kind: 'no-go', label: 'No answer' });
		expect(row.reasons).toEqual([{ title: 'No answer: Koda, some-model', text: 'The model wrote only thinking.' }]);
	});

	it('that answered after the model was busy is still done, with a note', () => {
		const row = turnRow(turn({ problems: [{ kind: 'retried', agent: 'coding', model: null, detail: '2 failed calls' }] }), 'en');
		expect(row.state.kind).toBe('go');
		expect(row.reasons).toEqual([{ title: 'Model was busy: Koda', text: '2 failed calls' }]);
	});

	it('that failed says why, and is named after the person outside a project', () => {
		const row = turnRow(turn({ status: 'failed', error: 'turn timed out', project_name: null, project_id: null, lane: 'chat' }), 'en');
		expect(row.state).toEqual({ kind: 'no-go', label: 'Failed' });
		expect(row.title).toBe('budi@kopi.test');
		expect(row.reasons[0].text).toBe('turn timed out');
	});
});

describe('a sandbox event', () => {
	it('names the new state and the one before', () => {
		const row = sandboxRow(sandbox(), 'en');
		expect(row.state).toEqual({ kind: 'go', label: 'Running' });
		expect(row.about).toBe('Was: Waking up');
	});

	it('that is a failed attempt says which one, and why', () => {
		const row = sandboxRow(sandbox({ state: 'starting', attempts: 2, error: 'mkdir: Permission denied' }), 'en');
		expect(row.state).toEqual({ kind: 'no-go', label: 'Attempt 2 failed' });
		expect(row.reasons[0].text).toBe('mkdir: Permission denied');
	});
});

describe('a build', () => {
	it('is the command that ran, with its output', () => {
		const row = buildRow(build({ status: 'failed', exit_code: 1 }), 'en');
		expect(row).toMatchObject({ state: { kind: 'no-go', label: 'Failed' }, about: 'npm run build', output: 'ok', took: '12s' });
	});

	it('for a publish is named so', () => {
		expect(buildRow(build({ kind: 'publish', command: null, runner: 'shipyard', seconds: null }), 'en')).toMatchObject({ about: 'Build for publishing', took: null });
	});
});

describe('a deployment', () => {
	it('says where it went, and where it stopped', () => {
		expect(deploymentRow(deployment(), 'en')).toMatchObject({ state: { kind: 'go', label: 'Live' }, about: 'Google Cloud Run, production' });
		const row = deploymentRow(deployment({ status: 'failed', phase: 'deploy', step: 'cloud_run_deploy', error: 'no room' }), 'en');
		expect(row.state.label).toBe('Failed');
		expect(row.facts).toContainEqual({ label: 'Stopped at', value: 'deploy, cloud_run_deploy' });
		expect(row.reasons[0].text).toBe('no room');
	});
});

describe('a log inside one project', () => {
	it('leads each line with what happened, not the project it is already in', () => {
		const line = inProject(buildRow(build(), 'en'));
		expect([line.title, line.about]).toEqual(['npm run build', '']);
		expect(line.facts.map((fact) => fact.label)).not.toContain('Owner');
		expect(inProject(sandboxRow(sandbox(), 'en')).facts.map((fact) => fact.label)).toEqual(['Provider', 'Sandbox']);
		expect(inProject(turnRow(turn(), 'en')).title).toBe('Koda, budi@kopi.test');
	});
});

