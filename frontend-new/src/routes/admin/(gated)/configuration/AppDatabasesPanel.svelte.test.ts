import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import type { AppDatabase } from '$lib/admin/api';
import AppDatabasesPanel from './AppDatabasesPanel.svelte';

const database: AppDatabase = {
	project_id: '6d3c5a52-9f0c-4b52-8f0e-0f7f6f1c2a11',
	project_name: 'Warung',
	environment: 'production',
	resource: 'warung-prod',
	created_at: '2026-12-01T00:00:00Z',
	checked_at: '2026-12-02T00:00:00Z',
};
const projects = [
	{ id: database.project_id, name: 'Warung', owner: 'ibu@warung.test' },
	{ id: '0d3c5a52-9f0c-4b52-8f0e-0f7f6f1c2a12', name: 'Klinik', owner: null },
];
const props = { databases: { ok: true as const, data: [database] }, projects, canManage: true, form: null };

describe('AppDatabasesPanel', () => {
	it('lists each registered database and asks for the addresses as write-only fields', async () => {
		const { container } = await render(AppDatabasesPanel, props);
		await expect.element(page.getByRole('cell', { name: 'warung-prod' })).toBeVisible();
		await expect.element(page.getByRole('option', { name: 'Warung (ibu@warung.test)' })).toBeInTheDocument();
		await expect.element(page.getByRole('option', { name: 'Klinik', exact: true })).toBeInTheDocument();
		for (const name of ['pooler_url', 'direct_url']) {
			const input = container.querySelector<HTMLInputElement>(`input[name="${name}"]`);
			expect(input?.type).toBe('password');
			expect(input?.value).toBe('');
		}
		expect(container.querySelector<HTMLInputElement>('input[name="environment"]')?.value).toBe('production');
	});

	it('asks before removing one, and names it', async () => {
		await render(AppDatabasesPanel, props);
		await page.getByRole('button', { name: 'Remove the database for Warung, production' }).click();
		await expect.element(page.getByRole('dialog', { name: 'Remove the database for Warung?' })).toBeVisible();
	});

	it('only shows the list to someone who can not change the configuration', async () => {
		const { container } = await render(AppDatabasesPanel, { ...props, canManage: false });
		await expect.element(page.getByRole('cell', { name: 'warung-prod' })).toBeVisible();
		expect(container.querySelector('input[name="pooler_url"]')).toBeNull();
		expect(container.querySelector('form, button[type="submit"]')).toBeNull();
		await expect.element(page.getByRole('button', { name: /^Remove the database/ })).not.toBeInTheDocument();
	});

	it('takes a project ID when the project list is out of reach', async () => {
		const { container } = await render(AppDatabasesPanel, { ...props, projects: null, databases: { ok: true, data: [] } });
		await expect.element(page.getByText('No app has a production database yet.')).toBeVisible();
		expect(container.querySelector('input[name="project_id"][type="text"]')).not.toBeNull();
	});

	it('says why a database was not saved', async () => {
		await render(AppDatabasesPanel, {
			...props,
			form: { action: 'registerDatabase', ok: false, problem: { status: 409, message: 'another app already uses that database; each app needs one of its own' } },
		});
		await expect.element(page.getByText('The database wasn’t saved')).toBeVisible();
		await expect.element(page.getByText(/each app needs one of its own/)).toBeVisible();
	});

	it('never picks an app for the person', async () => {
		const { container } = await render(AppDatabasesPanel, props);
		const select = container.querySelector<HTMLSelectElement>('select[name="project_id"]');
		expect(select?.value).toBe('');
		expect(select?.selectedOptions[0]?.text).toBe('Choose an app');
		expect(select?.required).toBe(true);
	});

	it('empties the form after a save but keeps production as the environment', async () => {
		const { container, rerender } = await render(AppDatabasesPanel, props);
		const input = (name: string) => container.querySelector<HTMLInputElement>(`input[name="${name}"]`);
		await page.getByLabelText('Name at Sumopod').fill('klinik-prod');
		await rerender({ form: { action: 'registerDatabase', ok: true, data: { section: 'sumopod', project: 'Klinik' } } });
		await expect.element(page.getByText('Database saved for Klinik')).toBeVisible();
		expect(input('resource')?.value).toBe('');
		expect(input('environment')?.value).toBe('production');
	});
});
