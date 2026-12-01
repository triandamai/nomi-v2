import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import LegalDocumentView from './LegalDocumentView.svelte';
import LegalGate from './LegalGate.svelte';
import LegalHubView from './LegalHubView.svelte';

afterEach(() => {
	document.body.innerHTML = '';
});

const doc = (lang: 'id' | 'en' = 'id') => ({
	lang,
	title: lang === 'id' ? 'Kebijakan Privasi' : 'Privacy Policy',
	summary: 'Menjelaskan data pribadi apa yang diproses Nomi.',
	version: '1.0',
	effective: '[TANGGAL BERLAKU]',
	updated: '[TANGGAL PEMBARUAN]',
	html: '<h2 id="ringkasan">Ringkasan</h2><p>Teks.</p><h2 id="1-siapa-kami">1. Siapa kami</h2><p>PT.</p>',
	toc: [
		{ id: 'ringkasan', label: 'Ringkasan' },
		{ id: '1-siapa-kami', label: '1. Siapa kami' },
	],
	pdf: lang === 'en' ? '/legal/privasi/pdf?lang=en' : '/legal/privasi/pdf',
	hrefs: { id: '/legal/privasi', en: '/legal/privasi?lang=en' },
	documents: [
		{ href: '/legal/privasi', label: 'Kebijakan Privasi', current: true },
		{ href: '/legal/ketentuan', label: 'Syarat dan Ketentuan' },
	],
});

describe('a legal document (Legal / Document)', () => {
	it('heads itself with its version, title, dates as written, and the binding-language notice', async () => {
		render(LegalDocumentView, doc());
		await expect.element(page.getByText('Legal · Versi 1.0')).toBeVisible();
		await expect.element(page.getByRole('heading', { level: 1, name: 'Kebijakan Privasi' })).toBeVisible();
		await expect.element(page.getByText('Berlaku [TANGGAL BERLAKU]')).toBeVisible();
		await expect.element(page.getByText('Diperbarui [TANGGAL PEMBARUAN]')).toBeVisible();
		await expect.element(page.getByText('Versi Bahasa Indonesia adalah versi yang berlaku. Versi bahasa Inggris adalah terjemahan.')).toBeVisible();
	});

	it('switches language by address, marking the one shown', async () => {
		render(LegalDocumentView, doc());
		const languages = page.getByRole('navigation', { name: 'Bahasa dokumen' });
		await expect.element(languages.getByRole('link', { name: 'Bahasa Indonesia' })).toHaveAttribute('aria-current', 'page');
		await expect.element(languages.getByRole('link', { name: 'English' })).toHaveAttribute('href', '/legal/privasi?lang=en');
	});

	it('downloads this version’s PDF in the language shown', async () => {
		render(LegalDocumentView, doc('en'));
		const pdf = page.getByRole('link', { name: 'Download PDF' }).first();
		await expect.element(pdf).toHaveAttribute('href', '/legal/privasi/pdf?lang=en');
		await expect.element(pdf).toHaveAttribute('download');
		await expect.element(page.getByText('Legal · Version 1.0')).toBeVisible();
	});

	it('lists its sections and the other documents, this one marked', async () => {
		await page.viewport(1512, 900);
		render(LegalDocumentView, doc());
		const toc = page.getByRole('navigation', { name: 'Di halaman ini' });
		await expect.element(toc.getByRole('link', { name: '1. Siapa kami' })).toHaveAttribute('href', '#1-siapa-kami');
		await expect.element(page.getByRole('navigation', { name: 'Dokumen legal' }).getByRole('link', { name: 'Kebijakan Privasi' })).toHaveAttribute('aria-current', 'location');
	});
});

describe('a document’s versions', () => {
	const history = [
		{ version: '1.1', effective: '1 Februari 2027', material: false, current: true, shown: false, href: '/legal/privasi', pdf: '/legal/privasi/pdf' },
		{ version: '1.0', effective: '1 Januari 2027', material: true, current: false, shown: true, href: '/legal/privasi/v/1.0', pdf: '/legal/privasi/v/1.0/pdf' },
	];

	it('lists every published version with its date, page and PDF, under “Riwayat versi”', async () => {
		render(LegalDocumentView, { ...doc(), version: '1.0', history });
		await expect.element(page.getByRole('link', { name: 'Riwayat versi' })).toHaveAttribute('href', '#riwayat-versi');
		const versions = page.getByRole('region', { name: 'Riwayat versi' });
		await expect.element(versions.getByRole('link', { name: 'Versi 1.1' })).toHaveAttribute('href', '/legal/privasi');
		await expect.element(versions.getByText('Versi 1.0')).toBeVisible();
		await expect.element(versions.getByRole('link', { name: /Unduh .* 1\.0 sebagai PDF/ })).toHaveAttribute('href', '/legal/privasi/v/1.0/pdf');
	});

	it('says an older version is no longer in effect, linking the one that is', async () => {
		render(LegalDocumentView, { ...doc(), version: '1.0', history, older: { currentHref: '/legal/privasi' } });
		await expect.element(page.getByText('Ini versi 1.0, yang sudah tidak berlaku.')).toBeVisible();
		await expect.element(page.getByRole('link', { name: 'Baca versi yang berlaku' })).toHaveAttribute('href', '/legal/privasi');
	});
});

describe('the hub (Legal / Hub)', () => {
	it('lists the published documents with their version and PDF', async () => {
		await page.viewport(1512, 900);
		render(LegalHubView, { lang: 'id', hrefs: { id: '/legal', en: '/legal?lang=en' }, documents: [{ slug: 'privasi', version: '1.1', title: 'Kebijakan Privasi', about: 'Data apa.', href: '/legal/privasi', pdf: '/legal/privasi/pdf' }] });
		await expect.element(page.getByRole('link', { name: 'Kebijakan Privasi', exact: true })).toHaveAttribute('href', '/legal/privasi');
		await expect.element(page.getByText('v1.1')).toBeVisible();
		await expect.element(page.getByRole('link', { name: 'Unduh Kebijakan Privasi sebagai PDF' })).toHaveAttribute('href', '/legal/privasi/pdf');
	});

	it('says when the documents can’t be loaded', async () => {
		render(LegalHubView, { lang: 'en', hrefs: { id: '/legal', en: '/legal?lang=en' }, documents: null });
		await expect.element(page.getByRole('alert')).toHaveTextContent('The legal documents can’t be loaded right now.');
	});
});

const gate = (welcome: boolean, onaccept = vi.fn(), onsignout = vi.fn()) => ({
	welcome,
	documents: [
		{ key: 'terms' as const, version: '1.0', href: '/legal/ketentuan' },
		{ key: 'privacy' as const, version: '1.0', href: '/legal/privasi' },
	],
	onaccept,
	onsignout,
});

describe('the consent gate (Legal / Acceptance gate, Welcome consent)', () => {
	it('can’t be accepted until the person says they’re 18 and agree', async () => {
		const onaccept = vi.fn();
		render(LegalGate, gate(false, onaccept));
		const accept = page.getByRole('button', { name: 'Agree and continue' });
		await expect.element(accept).toBeDisabled();
		await userEvent.click(page.getByRole('checkbox', { name: /18 or older/ }));
		await expect.element(accept).toBeEnabled();
		await userEvent.click(accept);
		expect(onaccept).toHaveBeenCalledWith(false);
	});

	it('names the two documents with their versions, each opening in a new tab', async () => {
		render(LegalGate, gate(false));
		const dialog = page.getByRole('dialog', { name: 'Before you go on, read our terms' });
		await expect.element(dialog).toBeVisible();
		const terms = dialog.getByRole('link', { name: /Terms and Conditions.*v1\.0/ });
		await expect.element(terms).toHaveAttribute('href', '/legal/ketentuan');
		await expect.element(terms).toHaveAttribute('target', '_blank');
		await expect.element(dialog.getByRole('checkbox', { name: /news and offers/ })).not.toBeInTheDocument();
	});

	it('welcomes a new account with an unticked marketing opt-in, sent only when ticked', async () => {
		const onaccept = vi.fn();
		render(LegalGate, gate(true, onaccept));
		await expect.element(page.getByRole('dialog', { name: 'Welcome to Nomi' })).toBeVisible();
		const marketing = page.getByRole('checkbox', { name: /news and offers/ });
		await expect.element(marketing).not.toBeChecked();
		await userEvent.click(page.getByRole('checkbox', { name: /18 or older/ }));
		await userEvent.click(marketing);
		await userEvent.click(page.getByRole('button', { name: 'Agree and start' }));
		expect(onaccept).toHaveBeenCalledWith(true);
	});

	it('has no way out but signing out: Escape doesn’t close it', async () => {
		const onsignout = vi.fn();
		render(LegalGate, gate(false, vi.fn(), onsignout));
		await userEvent.keyboard('{Escape}');
		await expect.element(page.getByRole('dialog')).toBeVisible();
		await userEvent.click(page.getByRole('button', { name: 'Sign out' }));
		expect(onsignout).toHaveBeenCalled();
	});

	it('is a bottom sheet on a phone', async () => {
		render(LegalGate, { ...gate(true), phone: true });
		await expect.element(page.getByRole('dialog', { name: 'Welcome to Nomi' })).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Agree and start' })).toBeDisabled();
		const sheet = document.querySelector('[data-sheet]')!.getBoundingClientRect();
		expect(Math.round(sheet.bottom)).toBe(window.innerHeight);
	});

	it('says when saving failed', async () => {
		render(LegalGate, { ...gate(false), error: 'Your agreement wasn’t saved. Try again.' });
		await expect.element(page.getByRole('alert')).toHaveTextContent('Your agreement wasn’t saved. Try again.');
	});
});
