import { createServer, type Server } from 'node:http';
import type { AddressInfo } from 'node:net';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { downloadPicture, isPublicAddress } from './download-picture';

describe('isPublicAddress', () => {
	it.each(['127.0.0.1', '10.0.0.4', '172.16.9.1', '192.168.1.1', '169.254.169.254', '100.64.0.1', '0.0.0.0', '224.0.0.1', '::1', '::', 'fd00::1', 'fe80::1', '::ffff:127.0.0.1', '64:ff9b::7f00:1', '::ffff:0:127.0.0.1', '2001:0:7f00:1::1', '2002:7f00:1::', '2001:db8::1', 'fec0::1', '100::1', 'not an address'])('keeps out %s', (address) => {
		expect(isPublicAddress(address)).toBe(false);
	});

	it.each(['93.184.216.34', '8.8.8.8', '2606:4700:4700::1111'])('lets %s through', (address) => {
		expect(isPublicAddress(address)).toBe(true);
	});
});

describe('downloadPicture', () => {
	let server: Server;
	let site: string;
	const onlyThisServer = (address: string) => address === '127.0.0.1';

	beforeAll(async () => {
		server = createServer(({ url }, response) => {
			if (url === '/picture') return response.end('picture');
			if (url === '/moved') return response.writeHead(302, { location: '/picture' }).end();
			if (url === '/inside') return response.writeHead(302, { location: 'http://169.254.169.254/secrets' }).end();
			if (url === '/file') return response.writeHead(302, { location: 'file:///etc/passwd' }).end();
			if (url === '/circle') return response.writeHead(302, { location: '/circle' }).end();
			if (url === '/huge') return response.end(new Uint8Array(17 * 1024 * 1024));
			response.writeHead(404).end();
		});
		await new Promise<void>((ready) => server.listen(0, '127.0.0.1', ready));
		site = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
	});
	afterAll(() => new Promise((closed) => server.close(closed)));

	it.each(['/picture', '/moved'])('brings the picture at %s', async (path) => {
		expect(new TextDecoder().decode(await downloadPicture(`${site}${path}`, onlyThisServer))).toBe('picture');
	});

	it.each([
		['/inside', 'not a public web address'],
		['/file', 'not a public web address'],
		['/circle', 'too many times'],
		['/huge', '16 MB'],
		['/nothing', 'status 404'],
	])('refuses %s', async (path, reason) => {
		await expect(downloadPicture(`${site}${path}`, onlyThisServer)).rejects.toThrow(reason);
	});

	it('never reaches our own network', async () => {
		const { port } = new URL(site);
		for (const host of ['127.0.0.1', 'localhost', '[::1]', '2130706433', '0x7f.1']) {
			await expect(downloadPicture(`http://${host}:${port}/picture`)).rejects.toThrow('not a public web address');
		}
	});
});
