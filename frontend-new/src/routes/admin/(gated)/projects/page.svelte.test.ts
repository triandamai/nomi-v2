import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import ProjectsPage from './+page.svelte';

vi.mock('$app/forms', () => ({
	enhance: () => ({ destroy: () => {} }),
}));

const sampleProject = {
	id: 'p1',
	org_id: 'o1',
	name: 'roti-pagi',
	owner_email: 'owner@roti.id',
	workspace: 'Roti Pagi',
	runtime: 'sandbox',
	created_at: '2026-06-01T08:00:00Z',
	sandbox_phase: 'running' as const,
	sandbox_records: 1,
	open_issues: 0,
	issues: 0,
};

afterEach(() => {
	vi.restoreAllMocks();
});

describe('admin projects page', () => {
	it('opens a project on its own page from its name', async () => {
		await render(ProjectsPage, {
			props: { data: { access: { projects: 'view' }, query: '', projects: { ok: true, data: [sampleProject] } } as never, form: null },
		});

		await expect.element(page.getByRole('link', { name: 'Open roti-pagi' })).toHaveAttribute('href', '/admin/projects/p1');
	});

	it('hides Transfer button for projects:view staff', async () => {
		await render(ProjectsPage, {
			props: {
				data: {
					access: { projects: 'view' },
					query: '',
					projects: { ok: true, data: [sampleProject] },
				} as never,
				form: null,
			},
		});

		await expect.element(page.getByText('roti-pagi')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Transfer' })).not.toBeInTheDocument();
	});

	it('opens Transfer dialog for projects:write staff, fetches orgs, and excludes current org', async () => {
		const fetchMock = vi.spyOn(globalThis, 'fetch').mockResolvedValue(
			new Response(
				JSON.stringify({
					organizations: [
						{ id: 'o1', name: 'Roti Pagi', is_personal: false, owner_email: 'owner@roti.id', member_count: 2, project_count: 1, created_at: '2026-06-01T08:00:00Z' },
						{ id: 'o2', name: 'Kopi Kita', is_personal: false, owner_email: 'budi@kopi.id', member_count: 3, project_count: 0, created_at: '2026-06-02T08:00:00Z' },
					],
					total: 2,
				}),
				{ status: 200, headers: { 'content-type': 'application/json' } },
			),
		);

		await render(ProjectsPage, {
			props: {
				data: {
					access: { projects: 'write' },
					query: '',
					projects: { ok: true, data: [sampleProject] },
				} as never,
				form: null,
			},
		});

		await page.getByRole('button', { name: 'Transfer' }).click();
		await expect.element(page.getByRole('dialog')).toBeVisible();
		await expect.poll(() => fetchMock.mock.calls.length).toBeGreaterThan(0);
		expect(String(fetchMock.mock.calls[0][0])).toBe('/admin/projects/orgs');

		const select = page.getByRole('combobox', { name: 'Destination organization' });
		await expect.element(select).toBeVisible();
		const optionTexts = await select.element().querySelectorAll('option');
		const labels = [...optionTexts].map((opt) => opt.textContent?.trim());
		expect(labels).toEqual(['Kopi Kita']);
		await expect.element(page.getByRole('button', { name: 'Transfer project' })).toBeEnabled();
	});
});
