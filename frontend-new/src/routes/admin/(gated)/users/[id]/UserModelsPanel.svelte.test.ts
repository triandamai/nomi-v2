import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { AdminUserModel } from '$lib/admin/api';
import UserModelsPanel from './UserModelsPanel.svelte';

const connected: AdminUserModel = { id: 'c1', label: 'CommandCode', provider: 'CommandCode', model_id: 'their/model', in_use: true, status: 'rejected', created_at: '2026-12-20T08:00:00Z' };
const saved: AdminUserModel = { id: 'saved-key', label: 'My key', provider: 'OpenAI', model_id: 'gpt-5', in_use: false, status: 'ok', created_at: null };

describe('the models a person added', () => {
	it('lists them and asks before deleting one', async () => {
		await page.viewport(1280, 800);
		await render(UserModelsPanel, { props: { models: { ok: true, data: [connected, saved] }, canDelete: true, form: null } });
		await expect.element(page.getByText('their/model')).toBeVisible();
		await expect.element(page.getByText('In use', { exact: true })).toBeVisible();
		await expect.element(page.getByText('Key refused')).toBeVisible();
		await page.getByRole('button', { name: 'Delete' }).first().click();
		await expect.element(page.getByRole('heading', { name: 'Delete CommandCode?' })).toBeVisible();
	});

	it('has no delete button for someone who may only look', async () => {
		await render(UserModelsPanel, { props: { models: { ok: true, data: [connected] }, canDelete: false, form: null } });
		await expect.element(page.getByText('their/model')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Delete' })).not.toBeInTheDocument();
	});

	it('says so when they added none, or when the list can’t load', async () => {
		const { rerender } = await render(UserModelsPanel, { props: { models: { ok: true, data: [] }, canDelete: true, form: null } });
		await expect.element(page.getByText('No models of their own')).toBeVisible();
		await rerender({ models: { ok: false, problem: { status: 500, message: 'boom' } } });
		await expect.element(page.getByText('Couldn’t load this user’s models')).toBeVisible();
	});
});
