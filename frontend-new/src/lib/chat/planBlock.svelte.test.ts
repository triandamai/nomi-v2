import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from '@vitest/browser/context';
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
		await render(PlanBlock, props());
		await expect.element(page.getByText('Write the brief')).toBeVisible();
		await expect.element(page.getByText('Ready to run this plan?')).toBeVisible();
		await page.getByRole('button', { name: 'Run plan' }).click();
		await expect.poll(() => calls.at(-1)).toEqual({ url: '/chat/c1/api/agent-plans/a1/run', method: 'POST', body: { mode: 'run' } });
		await expect.element(page.getByText('Ready to run this plan?')).not.toBeInTheDocument();
		await expect.element(page.getByText('Draft the slides')).toBeVisible();
	});

	it('researches only when that’s picked', async () => {
		const calls = backend('updated');
		await render(PlanBlock, props());
		await page.getByRole('radio', { name: /Research only/ }).click();
		await page.getByRole('button', { name: 'Run plan' }).click();
		await expect.poll(() => calls.at(-1)?.body).toEqual({ mode: 'research' });
	});

	it('sends what to change as the person’s message when they keep planning', async () => {
		backend('proposed');
		const onsend = vi.fn();
		await render(PlanBlock, props({ onsend }));
		await page.getByRole('radio', { name: /Keep planning/ }).click();
		await page.getByRole('textbox').fill('Add a slide on the team');
		await page.getByRole('button', { name: 'Send changes' }).click();
		expect(onsend).toHaveBeenCalledWith('Add a slide on the team');
	});

	it('says so when the plan couldn’t start, and keeps the choice', async () => {
		backend('proposed', { status: 409, body: { error: 'busy' } });
		await render(PlanBlock, props());
		await page.getByRole('button', { name: 'Run plan' }).click();
		await expect.element(page.getByText('The plan couldn’t start. Try again.')).toBeVisible();
		await expect.element(page.getByText('Ready to run this plan?')).toBeVisible();
	});

	it('shows a running plan without asking, and no ask while the crew works', async () => {
		backend('active');
		await render(PlanBlock, props());
		await expect.element(page.getByText('Write the brief')).toBeVisible();
		await expect.element(page.getByText('Ready to run this plan?')).not.toBeInTheDocument();
		vi.unstubAllGlobals();
		backend('proposed');
		await render(PlanBlock, props({ working: true }));
		await expect.element(page.getByText('Draft the slides').last()).toBeVisible();
		expect(page.getByText('Ready to run this plan?').elements()).toHaveLength(0);
	});
});
