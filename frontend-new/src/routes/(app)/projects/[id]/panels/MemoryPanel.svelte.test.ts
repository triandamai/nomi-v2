import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import type { ProjectMemoryDocsOverview } from '$lib/adapters/api';
import MemoryPanel from './MemoryPanel.svelte';

const sample: ProjectMemoryDocsOverview = {
	max_lines: 75,
	docs: [
		{
			id: 'mem-app-1',
			scope: 'app',
			filename: 'MEMORY.md',
			content: 'Always keep the content clear and minimal.',
			line_count: 1,
			updated_at: '2026-12-20T08:00:00Z',
		},
		{
			id: 'mem-org-1',
			scope: 'organization',
			filename: 'MEMORY.md',
			content: 'Kopi Kita Studio serves local cafes.',
			line_count: 1,
			updated_at: '2026-12-19T08:00:00Z',
		},
	],
};

describe('MemoryPanel', () => {
	it('displays App and Organization MEMORY.md files, line counter, and saves edits', async () => {
		const onsave = vi.fn().mockResolvedValue(true);
		const onloadhistory = vi.fn().mockResolvedValue(undefined);
		render(MemoryPanel, {
			data: sample,
			loading: false,
			failed: false,
			saving: false,
			history: [],
			historyLoading: false,
			canEdit: true,
			onretry: vi.fn(),
			oncreate: vi.fn().mockResolvedValue(null),
			onsave,
			ondelete: vi.fn().mockResolvedValue(true),
			onloadhistory,
			onrestore: vi.fn().mockResolvedValue(null),
		});

		await expect.element(page.getByText('1 of 75 lines')).toBeVisible();
		const editor = page.getByRole('textbox', { name: 'MEMORY.md' });
		await userEvent.fill(editor, 'Always keep copy short.\nUse IDR.');
		await userEvent.click(page.getByRole('button', { name: 'Save', exact: true }));
		expect(onsave).toHaveBeenCalledWith('mem-app-1', 'Always keep copy short.\nUse IDR.');

		await userEvent.click(page.getByRole('button', { name: 'Version history' }));
		expect(onloadhistory).toHaveBeenCalledWith('mem-app-1');
	});
});
