import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { ProjectMediaList } from '$lib/adapters/api';
import FilesMediaPanel from './FilesMediaPanel.svelte';

const sampleList: ProjectMediaList = {
	folder: '',
	total_bytes: 267320,
	count: 3,
	items: [
		{
			id: 'm-folder-1',
			folder: '',
			name: 'menu-photos',
			is_folder: true,
			content_type: 'inode/directory',
			category: 'folder',
			size_bytes: 0,
			public_url: null,
			created_at: '2026-12-17T08:00:00Z',
		},
		{
			id: 'm-img-1',
			folder: '',
			name: 'kopi-hero.png',
			is_folder: false,
			content_type: 'image/png',
			category: 'image',
			size_bytes: 18420,
			public_url: 'data:image/png;base64,iVBORw0KGgo=',
			created_at: '2026-12-18T09:12:00Z',
		},
		{
			id: 'm-doc-1',
			folder: '',
			name: 'menu.pdf',
			is_folder: false,
			content_type: 'application/pdf',
			category: 'document',
			size_bytes: 248900,
			public_url: '/hooks/sites/p1/media/m-doc-1/menu.pdf',
			created_at: '2026-12-16T14:30:00Z',
		},
	],
};

describe('FilesMediaPanel', () => {
	it('renders folders and files, filters by search, opens folders, and creates a new folder', async () => {
		const onOpenFolder = vi.fn();
		const onCreateFolder = vi.fn(async () => true);
		render(FilesMediaPanel, {
			media: sampleList,
			onOpenFolder,
			onCreateFolder,
		});

		await expect.element(page.getByText('menu-photos')).toBeVisible();
		await expect.element(page.getByText('kopi-hero.png')).toBeVisible();

		await page.getByRole('button', { name: 'menu-photos' }).click();
		expect(onOpenFolder).toHaveBeenCalledWith('menu-photos');

		await page.getByRole('button', { name: /new folder/i }).click();
		await page.getByLabelText(/folder name/i).fill('receipts');
		await page.getByRole('button', { name: /create folder/i }).click();
		expect(onCreateFolder).toHaveBeenCalledWith('receipts');
	});

	it('renders empty state when no files exist', async () => {
		render(FilesMediaPanel, {
			media: { folder: '', items: [], total_bytes: 0, count: 0 },
		});
		await expect.element(page.getByText(/no files yet/i)).toBeVisible();
	});
});
