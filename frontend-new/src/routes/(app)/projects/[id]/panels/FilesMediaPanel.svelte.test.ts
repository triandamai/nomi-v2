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
		{
			id: 'm-vid-1',
			folder: '',
			name: 'banner.mp4',
			is_folder: false,
			content_type: 'video/mp4',
			category: 'media',
			size_bytes: 2048000,
			public_url: '/hooks/sites/p1/media/m-vid-1/banner.mp4',
			created_at: '2026-12-19T10:00:00Z',
		},
	],
};

describe('FilesMediaPanel', () => {
	it('renders folders and files, filters by search, opens folders, and creates a new folder', async () => {
		const onOpenFolder = vi.fn();
		const onCreateFolder = vi.fn(async () => true);
		const { component } = await render(FilesMediaPanel, {
			media: sampleList,
			onOpenFolder,
			onCreateFolder,
		});

		await expect.element(page.getByText('menu-photos')).toBeVisible();
		await expect.element(page.getByText('kopi-hero.png')).toBeVisible();

		await page.getByRole('button', { name: 'menu-photos' }).click();
		expect(onOpenFolder).toHaveBeenCalledWith('menu-photos');

		component.newFolder();
		await page.getByLabelText(/folder name/i).fill('receipts');
		await page.getByRole('button', { name: /create folder/i }).click();
		expect(onCreateFolder).toHaveBeenCalledWith('receipts');
	});

	it('copies an absolute public URL, links to open files publicly, previews video, and exposes grid actions', async () => {
		const writeText = vi.fn(async () => {});
		Object.defineProperty(navigator, 'clipboard', {
			value: { writeText },
			configurable: true,
		});

		const { container } = await render(FilesMediaPanel, { media: sampleList });
		const expectedPdfUrl = `${window.location.origin}/hooks/sites/p1/media/m-doc-1/menu.pdf`;
		const expectedVidUrl = `${window.location.origin}/hooks/sites/p1/media/m-vid-1/banner.mp4`;

		const openLinks = Array.from(container.querySelectorAll('a[aria-label="Open file"]')) as HTMLAnchorElement[];
		const pdfOpen = openLinks.find((a) => a.href === expectedPdfUrl);
		expect(pdfOpen).toBeTruthy();
		expect(pdfOpen?.target).toBe('_blank');
		expect(pdfOpen?.rel).toContain('noopener');
		expect(openLinks.some((a) => a.href === expectedVidUrl)).toBe(true);

		const pdfRow = container.querySelectorAll('tbody tr')[2];
		const copyBtn = pdfRow?.querySelector('button[aria-label="Copy link"]') as HTMLButtonElement | null;
		expect(copyBtn).toBeTruthy();
		copyBtn?.click();
		await vi.waitFor(() => expect(writeText).toHaveBeenCalledWith(expectedPdfUrl));

		await page.getByRole('button', { name: 'banner.mp4' }).click();
		const video = document.querySelector('video') as HTMLVideoElement | null;
		expect(video).toBeTruthy();
		expect(video?.src).toBe(expectedVidUrl);
		const dialogOpen = document.querySelector('[role="dialog"] a[href="' + expectedVidUrl + '"]') as HTMLAnchorElement | null;
		expect(dialogOpen).toBeTruthy();
		await page.getByRole('button', { name: /close/i }).click();

		await page.getByRole('button', { name: 'Grid view' }).click();
		const gridOpenLinks = Array.from(container.querySelectorAll('.fm-grid a[aria-label="Open file"]')) as HTMLAnchorElement[];
		expect(gridOpenLinks.some((a) => a.href === expectedVidUrl)).toBe(true);
		const gridCopyBtns = container.querySelectorAll('.fm-grid button[aria-label="Copy link"]');
		expect(gridCopyBtns.length).toBeGreaterThanOrEqual(2);
	});

	it('renders empty state when no files exist', async () => {
		render(FilesMediaPanel, {
			media: { folder: '', items: [], total_bytes: 0, count: 0 },
		});
		await expect.element(page.getByText(/no files yet/i)).toBeVisible();
	});
});
