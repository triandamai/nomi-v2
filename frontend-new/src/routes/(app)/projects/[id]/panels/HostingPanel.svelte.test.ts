import { page } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { m } from '$lib/paraglide/messages';
import type { HostingMap } from '$lib/adapters/api';
import HostingPanel from './HostingPanel.svelte';

const MAP: HostingMap = {
	app: {
		name: 'Kopi Senja',
		url: 'https://kopi-senja.nomiapp.web.id',
		region: 'asia-southeast2',
		host: 'cloud_run',
		version: 3,
		domains: [
			{ hostname: 'kopisenja.com', ready: true },
			{ hostname: 'baru.kopisenja.com', ready: false },
		],
	},
	relay: { url: 'https://relay.test/p/kopi', region: 'asia-southeast2', state: 'ready' },
	functions: { url: 'https://relay.test/p/kopi/functions', region: 'asia-southeast1', names: ['place-order', 'send-receipt'] },
};

const node = (name: string) => page.getByRole('listitem', { name, exact: true });

describe('HostingPanel', () => {
	it('draws the app, its Relay and the functions with their addresses and regions', async () => {
		await render(HostingPanel, { map: MAP });
		await expect.element(node('Kopi Senja').getByRole('link', { name: 'kopi-senja.nomiapp.web.id' })).toHaveAttribute('href', 'https://kopi-senja.nomiapp.web.id');
		await expect.element(node('Kopi Senja').getByRole('link', { name: 'kopisenja.com', exact: true })).toHaveAttribute('href', 'https://kopisenja.com');
		await expect.element(node('Kopi Senja').getByText('baru.kopisenja.com')).toBeVisible();
		await expect.element(node('Kopi Senja').getByText(m.hosting_domain_waiting())).toBeVisible();
		await expect.element(node('Kopi Senja').getByText('Jakarta (asia-southeast2)')).toBeVisible();
		await expect.element(node('Kopi Senja').getByText('Cloud run', { exact: true })).toBeVisible();
		await expect.element(node('Kopi Senja').getByText('#3')).toBeVisible();
		await expect.element(node('Kopi Senja').getByText(m.hosting_domain_ready())).toBeVisible();
		await expect.element(node(m.hosting_relay()).getByText(m.hosting_state_ready())).toBeVisible();
		await expect.element(node(m.hosting_relay()).getByText('relay.test/p/kopi')).toBeVisible();
		await expect.element(node(m.hosting_functions()).getByText('Singapore')).toBeVisible();
		await expect.element(node(m.hosting_functions()).getByText('relay.test/p/kopi/functions')).toBeVisible();
		await expect.element(node(m.hosting_functions()).getByText('place-order')).toBeVisible();
	});

	it('copies an address', async () => {
		const writeText = vi.spyOn(navigator.clipboard, 'writeText').mockResolvedValue();
		await render(HostingPanel, { map: MAP });
		await node(m.hosting_relay()).getByRole('button', { name: m.hosting_copy({ name: m.hosting_relay() }) }).click();
		expect(writeText).toHaveBeenCalledWith('https://relay.test/p/kopi');
		writeText.mockRestore();
	});

	it('says when Relay isn’t working, and leaves out what isn’t known', async () => {
		const { container } = await render(HostingPanel, {
			map: { ...MAP, relay: { url: null, region: null, state: 'failed' }, functions: { url: null, region: null, names: null } },
		});
		await expect.element(node(m.hosting_relay()).getByText(m.hosting_state_failed())).toBeVisible();
		expect(container.textContent).not.toContain('null');
		await expect.element(node(m.hosting_functions()).getByText(m.hosting_functions_none())).not.toBeInTheDocument();
	});

	it('opens every working address in a new tab', async () => {
		await render(HostingPanel, { map: MAP });
		for (const [part, name, url] of [
			['Kopi Senja', 'kopi-senja.nomiapp.web.id', 'https://kopi-senja.nomiapp.web.id'],
			['Kopi Senja', 'kopisenja.com', 'https://kopisenja.com'],
			[m.hosting_relay(), 'relay.test/p/kopi', 'https://relay.test/p/kopi'],
			[m.hosting_functions(), 'relay.test/p/kopi/functions', 'https://relay.test/p/kopi/functions'],
		]) {
			const link = node(part).getByRole('link', { name, exact: true });
			await expect.element(link).toHaveAttribute('href', url);
			await expect.element(link).toHaveAttribute('target', '_blank');
			await expect.element(link).toHaveAttribute('title', name);
			expect(link.element().querySelector('svg')).not.toBeNull();
		}
		expect(node('Kopi Senja').getByRole('link', { name: 'baru.kopisenja.com' }).elements()).toHaveLength(0);
	});

	it('keeps a long address on one line and cuts it short', async () => {
		const host = document.createElement('div');
		host.style.width = '320px';
		document.body.append(host);
		const long = `https://relay.test/p/${'kopi-senja-'.repeat(8)}`;
		await render(HostingPanel, { target: host, props: { map: { ...MAP, relay: { ...MAP.relay!, url: long } } } });
		const text = [...host.querySelectorAll<HTMLElement>('.hp-long')].find((one) => one.textContent?.includes('senja-kopi'))!;
		expect(text.scrollWidth).toBeGreaterThan(text.clientWidth);
		expect(text.clientHeight).toBeLessThan(parseFloat(getComputedStyle(text).lineHeight) * 1.5);
		expect(getComputedStyle(text).textOverflow).toBe('ellipsis');
		const link = text.closest('a')!.getBoundingClientRect();
		expect(link.right).toBeLessThanOrEqual(text.closest('.hp-card')!.getBoundingClientRect().right);
		host.remove();
	});

	it.each([320, 1000])('lines the copy button up with the statuses, big enough to tap, at %i wide', async (width) => {
		const host = document.createElement('div');
		host.style.width = `${width}px`;
		document.body.append(host);
		await render(HostingPanel, { target: host, props: { map: MAP } });
		const copy = host.querySelector<HTMLElement>('.hp-copy')!;
		const card = copy.closest('.hp-card')!;
		expect(copy.getBoundingClientRect().width).toBe(width === 320 ? 44 : 32);
		expect(copy.querySelector('svg')!.getBoundingClientRect().right).toBeCloseTo(card.querySelector('.hp-status')!.getBoundingClientRect().right, 0);
		host.remove();
	});

	it('puts the domains in a card right below the app, and joins each part to the next', async () => {
		const host = document.createElement('div');
		host.style.width = '1000px';
		document.body.append(host);
		await render(HostingPanel, { target: host, props: { map: MAP } });
		const [app, domains, relay] = [...host.querySelectorAll<HTMLElement>('.hp-card')].map((card) => card.getBoundingClientRect());
		expect(domains.left).toBe(app.left);
		expect(domains.top).toBeGreaterThanOrEqual(app.bottom);
		expect(relay.top).toBe(app.top);
		const line = getComputedStyle(host.querySelectorAll('.hp-zone')[1].querySelector('.hp-card')!, '::before');
		expect(Math.abs(parseFloat(line.width) - (relay.left - app.right))).toBeLessThanOrEqual(1);
		host.remove();
	});

	it('says when a region isn’t known', async () => {
		await render(HostingPanel, { map: { ...MAP, app: { ...MAP.app!, region: null, host: 'fly' } } });
		await expect.element(node('Kopi Senja').getByText(m.hosting_region_unknown())).toBeVisible();
	});

	it.each([
		['cloud_run', 'Cloud run'],
		['cloudflare', 'Worker platform'],
		['fly', 'Managed compute'],
		['shipyard', m.hosting_host_nomi()],
	])('says what an app on %s runs on', async (host, name) => {
		await render(HostingPanel, { map: { ...MAP, app: { ...MAP.app!, host } } });
		await expect.element(node('Kopi Senja').getByText(name, { exact: true })).toBeVisible();
	});

	it('draws the app alone when it has no Relay', async () => {
		await render(HostingPanel, { map: { ...MAP, relay: null, functions: null } });
		expect(page.getByRole('listitem', { name: m.hosting_relay() }).elements()).toHaveLength(0);
		await expect.element(node('Kopi Senja')).toBeVisible();
	});

	it('offers to publish before anything is live, and to try again when it couldn’t load', async () => {
		const onPublish = vi.fn();
		const onRetry = vi.fn();
		const empty = await render(HostingPanel, { map: { app: null, relay: null, functions: null }, onPublish });
		await page.getByRole('button', { name: m.hosting_publish() }).click();
		expect(onPublish).toHaveBeenCalledOnce();
		await empty.unmount();
		const failed = await render(HostingPanel, { map: null, failed: true, onRetry });
		await page.getByRole('button', { name: m.action_retry() }).click();
		expect(onRetry).toHaveBeenCalledOnce();
		await failed.unmount();
		const { container } = await render(HostingPanel, { map: null, loading: true });
		expect(container.querySelector('[aria-busy="true"]')).not.toBeNull();
	});

	it('stays inside a small phone', async () => {
		const host = document.createElement('div');
		host.style.width = '320px';
		document.body.append(host);
		await render(HostingPanel, { target: host, props: { map: MAP } });
		expect(host.scrollWidth).toBeLessThanOrEqual(320);
		host.remove();
	});
});
