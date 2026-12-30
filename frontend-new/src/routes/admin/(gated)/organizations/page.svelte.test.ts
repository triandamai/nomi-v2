import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import OrganizationsPage from './+page.svelte';

vi.mock('$app/state', () => ({
	page: { url: new URL('http://localhost/admin/organizations'), state: {} },
}));

const sampleOrgs = [
	{ id: 'o1', name: 'Kopi Kita', is_personal: false, owner_email: 'budi@kopi.id', member_count: 4, project_count: 3, created_at: '2026-06-01T08:00:00Z' },
	{ id: 'o2', name: 'Ana Personal', is_personal: true, owner_email: 'ana@kopi.id', member_count: 1, project_count: 1, created_at: '2026-06-02T08:00:00Z' },
];

describe('admin organizations page', () => {
	it('renders populated team and personal organizations with projects link', async () => {
		await render(OrganizationsPage, {
			props: {
				data: {
					access: { organizations: 'view', projects: 'view' },
					list: { ok: true, data: { organizations: sampleOrgs, total: 2 } },
					query: '',
					kind: 'all',
					page: 1,
					pageSize: 20,
				} as never,
			},
		});

		await expect.element(page.getByRole('heading', { level: 1, name: 'Organizations' })).toBeVisible();
		await expect.element(page.getByText('Kopi Kita')).toBeVisible();
		await expect.element(page.getByText('Ana Personal')).toBeVisible();
		await expect.element(page.getByRole('link', { name: 'Kopi Kita: 3 projects' })).toHaveAttribute('href', '/admin/projects?org=o1');
	});

	it('renders search empty, empty, and error states', async () => {
		const { rerender } = await render(OrganizationsPage, {
			props: {
				data: {
					access: { organizations: 'view' },
					list: { ok: true, data: { organizations: [], total: 0 } },
					query: 'missing',
					kind: 'all',
					page: 1,
					pageSize: 20,
				} as never,
			},
		});
		await expect.element(page.getByText('No organization matches “missing”')).toBeVisible();

		await rerender({
			data: {
				access: { organizations: 'view' },
				list: { ok: true, data: { organizations: [], total: 0 } },
				query: '',
				kind: 'all',
				page: 1,
				pageSize: 20,
			} as never,
		});
		await expect.element(page.getByText('No organizations yet')).toBeVisible();

		await rerender({
			data: {
				access: { organizations: 'view' },
				list: { ok: false, problem: { status: 500, message: 'boom' } },
				query: '',
				kind: 'all',
				page: 1,
				pageSize: 20,
			} as never,
		});
		await expect.element(page.getByText('Organizations couldn’t be loaded')).toBeVisible();
	});
});
