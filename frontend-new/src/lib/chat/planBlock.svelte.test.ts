import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import PlanBlock from './PlanBlock.svelte';

const content = '- [ ] Write the brief\n- [ ] Draft the slides';
const plan = (state: string) => ({ id: 'p1', title: 'Pitch deck', version: 1, content, state });

function backend(state: string, run: { status: number; body: unknown } = { status: 202, body: { user_message_id: 'm9', turn_job_id: 't9' } }) {
	const calls: { url: string; method: string; body: unknown }[] = [];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (url: string, init: RequestInit = {}) => {
			calls.push({ url, method: init.method ?? 'GET', body: init.body ? JSON.parse(String(init.body)) : undefined });
			if (url.endsWith('/run')) return Response.json(run.body, { status: run.status });
			return Response.json({ plans: [plan(state)], build: null });
		}),
	);
	return calls;
}

function inRoot(): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', 'light');
	host.style.width = '100%';
	document.body.append(host);
	return host;
}

const props = (extra: Record<string, unknown> = {}) => ({
	api: '/chat/c1/api',
	agentSessionId: 'a1',
	planId: 'p1',
	title: 'Pitch deck',
	agent: 'rena' as const,
	name: 'Rena',
	working: false,
	onstop: () => {},
	onsend: () => {},
	...extra,
});

afterEach(() => vi.unstubAllGlobals());

describe('PlanBlock on a desktop', () => {
	it('asks to run a proposed plan, and runs it through the backend’s run route', async () => {
		const calls = backend('proposed');
		const host = inRoot();
		await render(PlanBlock, { target: host, props: props() });
		await expect.element(page.getByText('Write the brief')).toBeVisible();
		await page.getByRole('button', { name: 'Start plan' }).click();
		await expect.poll(() => calls.at(-1)).toEqual({ url: '/chat/c1/api/agent-plans/a1/run', method: 'POST', body: { mode: 'run' } });
		await expect.element(page.getByRole('button', { name: 'Start plan' })).not.toBeInTheDocument();
		await expect.element(page.getByText('Draft the slides')).toBeVisible();
		host.remove();
	});

	it('researches only when Check first is picked', async () => {
		const calls = backend('updated');
		const host = inRoot();
		await render(PlanBlock, { target: host, props: props() });
		await page.getByRole('button', { name: 'Check first' }).click();
		await expect.poll(() => calls.at(-1)?.body).toEqual({ mode: 'research' });
		host.remove();
	});

	it('sends what to change as the person’s message when Change plan is used', async () => {
		backend('proposed');
		const onsend = vi.fn();
		const host = inRoot();
		await render(PlanBlock, { target: host, props: props({ onsend }) });
		await page.getByRole('button', { name: 'Change plan' }).click();
		await page.getByRole('textbox', { name: 'Plan changes' }).fill('Add a slide on the team');
		await page.getByRole('button', { name: 'Send changes' }).click();
		expect(onsend).toHaveBeenCalledWith('Add a slide on the team');
		host.remove();
	});

	it('says so when the plan couldn’t start, and keeps the action bar', async () => {
		backend('proposed', { status: 409, body: { error: 'busy' } });
		const host = inRoot();
		await render(PlanBlock, { target: host, props: props() });
		await page.getByRole('button', { name: 'Start plan' }).click();
		await expect.element(page.getByText('The plan couldn’t start. Try again.')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Start plan' })).toBeVisible();
		host.remove();
	});

	it('shows a running plan without Start plan, and hides actions while the crew works', async () => {
		backend('active');
		const host = inRoot();
		await render(PlanBlock, { target: host, props: props() });
		await expect.element(page.getByText('Write the brief')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Start plan' })).not.toBeInTheDocument();
		host.remove();

		vi.unstubAllGlobals();
		backend('proposed');
		const host2 = inRoot();
		await render(PlanBlock, { target: host2, props: props({ working: true }) });
		await expect.element(page.getByText('Draft the slides').last()).toBeVisible();
		expect(page.getByRole('button', { name: 'Start plan' }).elements()).toHaveLength(0);
		host2.remove();
	});
});
