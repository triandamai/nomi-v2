import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import PeopleDetailPage from './+page.svelte';

vi.mock('$app/forms', () => ({
	enhance: () => ({ destroy: () => {} }),
}));

const person = {
	id: 'u1',
	email: 'ana@kopikita.id',
	created_at: '2026-06-01T08:00:00Z',
	is_platform_admin: false,
	display_name: 'Ana',
	username: 'ana',
	plan_name: 'Starter',
	custom_quota: false,
	monthly_tokens: 1_000_000,
	tokens_used: 120_000,
	tokens_all_time: 500_000,
	project_count: 1,
	permissions: [{ id: 'g1', scope_type: 'org', org_id: 'o1', org_name: 'Kopi Kita', resource: 'member', actions: ['manage'], created_at: '2026-06-01T08:00:00Z' }],
	memberships: [{ org_id: 'o1', org_name: 'Kopi Kita', role: 'owner' }],
};

describe('admin people detail page', () => {
	it('renders profile and workspaces without admin access or workspace grants controls', async () => {
		await render(PeopleDetailPage, {
			props: {
				data: {
					access: { people: 'manage', user: 'manage', plans: 'view' },
					title: person.email,
					tab: 'overview',
					storageCategory: 'all',
					storageProjectId: '',
					person: { ok: true, data: person },
					orgs: { ok: true, data: [{ id: 'o2', name: 'Warung Maju' }] },
					subscription: null,
					plans: null,
					projects: null,
					storage: null,
				} as never,
				form: null,
			},
		});

		await expect.element(page.getByRole('heading', { level: 1, name: 'ana@kopikita.id' })).toBeVisible();
		await expect.element(page.getByText('Kopi Kita', { exact: true })).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Add to workspace' })).toBeVisible();
		await expect.element(page.getByRole('region', { name: 'Admin access' })).not.toBeInTheDocument();
		await expect.element(page.getByRole('region', { name: 'Workspace grants' })).not.toBeInTheDocument();
		await expect.element(page.getByRole('button', { name: 'Revoke' })).not.toBeInTheDocument();
	});
});
