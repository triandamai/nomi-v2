import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import type { LogRow } from '$lib/admin/logs';
import LogView from './LogView.svelte';

const row = (over: Partial<LogRow> = {}): LogRow => ({ id: '1', title: 'roti-pagi', state: { kind: 'no-go', label: 'No answer' }, about: 'Koda', at: '2026-12-29T07:31:00Z', took: '1m 35s', facts: [{ label: 'Person', value: 'budi@kopi.test' }], reasons: [{ title: 'No answer: Koda', text: 'The model wrote only thinking.' }], output: 'npm ERR! missing script', ...over });
const props = (over = {}) => ({ title: 'Agent turn log', intro: 'Every turn.', path: '/admin/observability/turns', query: 'roti', problems: false, rows: [row()], page: 1, more: true, ...over });

describe('LogView', () => {
	it('opens a line to show the reason, the facts and the output', async () => {
		await render(LogView, { props: props() });
		await expect.element(page.getByText('npm ERR! missing script')).not.toBeVisible();
		await page.getByText('roti-pagi').click();
		await expect.element(page.getByText('npm ERR! missing script')).toBeVisible();
		await expect.element(page.getByText('budi@kopi.test')).toBeVisible();
	});

	it('keeps the search when narrowing to problems and when turning the page', async () => {
		await render(LogView, { props: props() });
		await expect.element(page.getByRole('link', { name: 'Problems only' })).toHaveAttribute('href', '/admin/observability/turns?query=roti&problems=true');
		await expect.element(page.getByRole('link', { name: 'Next' })).toHaveAttribute('href', '/admin/observability/turns?query=roti&page=2');
	});

	it('says so when nothing matches', async () => {
		await render(LogView, { props: props({ rows: [], more: false }) });
		await expect.element(page.getByText('Nothing matches')).toBeVisible();
	});

	it('says so when nothing went wrong or nothing happened yet', async () => {
		const { rerender } = await render(LogView, { props: props({ rows: [], more: false, query: '', problems: true }) });
		await expect.element(page.getByText('No problems')).toBeVisible();
		await rerender(props({ rows: [], more: false, query: '' }));
		await expect.element(page.getByText('Nothing here yet')).toBeVisible();
	});

	it('sits inside a page of its own, keeping that page’s tab in every link', async () => {
		const { container } = await render(LogView, { props: props({ heading: 'none', path: '/admin/projects/p1', keep: { tab: 'crew' } }) });
		await expect.element(page.getByRole('heading', { name: 'Agent turn log' })).not.toBeInTheDocument();
		await expect.element(page.getByRole('list', { name: 'Agent turn log' })).toBeVisible();
		await expect.element(page.getByRole('link', { name: 'Problems only' })).toHaveAttribute('href', '/admin/projects/p1?tab=crew&query=roti&problems=true');
		await expect.element(page.getByRole('link', { name: 'Next' })).toHaveAttribute('href', '/admin/projects/p1?tab=crew&query=roti&page=2');
		expect(container.querySelector<HTMLInputElement>('input[type="hidden"][name="tab"]')?.value).toBe('crew');
	});
});
