import { lookup } from 'node:dns';
import { get as getPlain, type IncomingMessage } from 'node:http';
import { get as getSecure } from 'node:https';
import { BlockList, isIP, type LookupFunction } from 'node:net';
import { isWebAddress } from '$refs/ref-labels';
import { MOST_BYTES, PictureProblem, TOO_BIG } from './picture-problem';

const MOST_MOVES = 3;
const LONGEST_WAIT_MS = 15_000;
const HEADERS = { accept: 'image/*', 'user-agent': 'Mozilla/5.0 (compatible; picture-download/1.0)' };
const OR_UPLOAD = 'Leave it out to get an address you can upload the file to.';

const PRIVATE_IPV4 = ['0.0.0.0/8', '10.0.0.0/8', '100.64.0.0/10', '127.0.0.0/8', '169.254.0.0/16', '172.16.0.0/12', '192.0.0.0/24', '192.168.0.0/16', '198.18.0.0/15', '224.0.0.0/3'];
const PUBLIC_IPV6 = '2000::/3';
const PRIVATE_IPV6 = ['2001::/23', '2001:db8::/32', '2002::/16'];

function listOf(family: 'ipv4' | 'ipv6', ranges: string[]): BlockList {
	const list = new BlockList();
	for (const range of ranges) {
		const [start, bits] = range.split('/');
		list.addSubnet(start, Number(bits), family);
	}
	return list;
}

const privateIpv4 = listOf('ipv4', PRIVATE_IPV4);
const privateIpv6 = listOf('ipv6', PRIVATE_IPV6);
const publicIpv6 = listOf('ipv6', [PUBLIC_IPV6]);

export function isPublicAddress(address: string): boolean {
	if (isIP(address) === 4) return !privateIpv4.check(address);
	return isIP(address) === 6 && publicIpv6.check(address, 'ipv6') && !privateIpv6.check(address, 'ipv6');
}

const notPublic = () => new PictureProblem('"picture_url" is not a public web address.');

const lookupAllowed =
	(isAllowed: (address: string) => boolean): LookupFunction =>
	(host, options, done) =>
		lookup(host, { ...options, all: true }, (problem, found) => {
			if (problem) return done(problem, '');
			if (!found.every(({ address }) => isAllowed(address))) return done(notPublic(), '');
			if (options.all) return done(null, found);
			done(null, found[0].address, found[0].family);
		});

function open(url: URL, isAllowed: (address: string) => boolean, signal: AbortSignal): Promise<IncomingMessage> {
	const host = url.hostname.replace(/^\[|\]$/g, '');
	if (!isWebAddress(url.href) || (isIP(host) && !isAllowed(host))) throw notPublic();
	const get = url.protocol === 'https:' ? getSecure : getPlain;
	return new Promise((answered, failed) => {
		get(url, { lookup: lookupAllowed(isAllowed), signal, headers: HEADERS }, answered).on('error', failed);
	});
}

async function readAll(response: IncomingMessage): Promise<Uint8Array> {
	const chunks: Buffer[] = [];
	let size = 0;
	for await (const chunk of response) {
		size += chunk.length;
		if (size > MOST_BYTES) throw new PictureProblem(TOO_BIG);
		chunks.push(chunk);
	}
	return Buffer.concat(chunks);
}

async function follow(address: string, isAllowed: (address: string) => boolean): Promise<Uint8Array> {
	const signal = AbortSignal.timeout(LONGEST_WAIT_MS);
	let url = new URL(address);
	for (let moves = 0; moves <= MOST_MOVES; moves += 1) {
		const response = await open(url, isAllowed, signal);
		const { statusCode = 0, headers } = response;
		if (statusCode === 200) return readAll(response);
		response.destroy();
		if (statusCode < 300 || statusCode >= 400 || !headers.location) throw new PictureProblem(`"picture_url" answered with status ${statusCode}. ${OR_UPLOAD}`);
		url = new URL(headers.location, url);
	}
	throw new PictureProblem('"picture_url" sends to another address too many times.');
}

export async function downloadPicture(address: string, isAllowed = isPublicAddress): Promise<Uint8Array> {
	try {
		return await follow(address, isAllowed);
	} catch (problem) {
		if (problem instanceof PictureProblem) throw problem;
		throw new PictureProblem(`The picture at "picture_url" could not be downloaded. ${OR_UPLOAD}`, { cause: problem });
	}
}
