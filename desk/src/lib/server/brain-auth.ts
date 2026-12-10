import { timingSafeEqual } from 'node:crypto';

const MIN_TOKEN_LENGTH = 16;

export function hasBrainBearerToken(request: Request, configured = process.env.DESK_BRAIN_TOKEN): boolean {
	const secret = configured?.trim() ?? '';
	if (secret.length < MIN_TOKEN_LENGTH) return false;
	const header = request.headers.get('authorization')?.trim() ?? '';
	if (!header.toLowerCase().startsWith('bearer ')) return false;
	const provided = header.slice(7).trim();
	const a = Buffer.from(provided, 'utf8');
	const b = Buffer.from(secret, 'utf8');
	if (a.length !== b.length) return false;
	return timingSafeEqual(a, b);
}

export function isBrainReadRequest(pathname: string, method: string): boolean {
	if (method !== 'GET') return false;
	return (
		/^\/api\/brain\/(llms\.txt|llms-full\.txt|context\.json)\/?$/.test(pathname) ||
		/^\/api\/wiki(\/export\.md)?\/?$/.test(pathname)
	);
}
