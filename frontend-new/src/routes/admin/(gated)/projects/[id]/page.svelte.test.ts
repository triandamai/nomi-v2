import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import ProjectPage from './+page.svelte';

const project = { id: 'p1', org_id: 'o1', name: 'warung-kopi', owner_email: 'budi@kopi.test', workspace: 'Kopi Budi', runtime: 'sandbox', created_at: '2026-12-01T00:00:00Z', sandbox_phase: 'running' as const, sandbox_records: 2, open_issues: 1, issues: 3 };
const turn = { id: 't1', lane: 'build', project_id: 'p1', project_name: 'warung-kopi', person_email: 'budi@kopi.test', crew: ['coding'], status: 'failed', attempts: 1, waited_seconds: 2, ran_seconds: 95, error: 'turn timed out', problems: [], created_at: '2026-12-30T07:31:00Z' };
const base = { title: 'warung-kopi', logs: true, project: { ok: true, data: project }, query: '', problems: false };

describe('one project in admin', () => {
	it('names the project, its owner and workspace, and links each tab', async () => {
		await render(ProjectPage, { props: { data: { ...base, tab: 'sandbox', feed: { ok: true, data: { entries: [], page: 1, more: false } } } as never } });
		await expect.element(page.getByRole('heading', { name: 'warung-kopi' })).toBeVisible();
		await expect.element(page.getByText('Owner budi@kopi.test, workspace Kopi Budi')).toBeVisible();
		const tabs = page.getByRole('navigation', { name: 'Project sections' });
		await expect.element(tabs.getByRole('link', { name: 'Sandbox' })).toHaveAttribute('aria-current', 'page');
		await expect.element(tabs.getByRole('link', { name: 'Crew' })).toHaveAttribute('href', '/admin/projects/p1?tab=crew');
		await expect.element(tabs.getByRole('link', { name: 'Issues' })).toHaveAttribute('href', '/admin/projects/p1?tab=issues');
		await expect.element(page.getByText('Nothing here yet')).toBeVisible();
	});

	it('shows the crew’s turns with the tab kept on its links', async () => {
		await render(ProjectPage, { props: { data: { ...base, tab: 'crew', feed: { ok: true, data: { entries: [turn], page: 1, more: true } } } as never } });
		await expect.element(page.getByText('turn timed out')).not.toBeVisible();
		await expect.element(page.getByRole('link', { name: 'Next' })).toHaveAttribute('href', '/admin/projects/p1?tab=crew&page=2');
		await expect.element(page.getByRole('link', { name: 'Problems only' })).toHaveAttribute('href', '/admin/projects/p1?tab=crew&problems=true');
	});

	it('shows its issues, and only them without the logs', async () => {
		const issues = { ok: true, data: { project: { id: 'p1', name: 'warung-kopi' }, issues: [{ number: 1, title: 'Menu tidak muncul', kind: 'bug', severity: 'high', status: 'open', column_name: null, created_at: '2026-12-01T00:00:00Z', updated_at: '2026-12-02T00:00:00Z', closed_at: null }] } };
		await render(ProjectPage, { props: { data: { ...base, logs: false, tab: 'issues', issues } as never } });
		await expect.element(page.getByText('Menu tidak muncul')).toBeVisible();
		await expect.element(page.getByRole('link', { name: 'Crew' })).not.toBeInTheDocument();
	});

	it('says plainly when the log could not load', async () => {
		await render(ProjectPage, { props: { data: { ...base, tab: 'builds', feed: { ok: false, problem: { status: 502, message: 'bad gateway' } } } as never } });
		await expect.element(page.getByText('The log couldn’t be loaded')).toBeVisible();
	});

	it('says plainly when the project could not load', async () => {
		await render(ProjectPage, { props: { data: { ...base, title: 'Projects', project: { ok: false, problem: { status: 500, message: 'boom' } }, tab: 'sandbox', feed: { ok: true, data: { entries: [], page: 1, more: false } } } as never } });
		await expect.element(page.getByText('Couldn’t load this project')).toBeVisible();
	});
});
