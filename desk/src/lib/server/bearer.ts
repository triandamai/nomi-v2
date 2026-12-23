import { timingSafeEqual } from 'node:crypto';

const MIN_SECRET_LENGTH = 16;

export function hasBearer(request: Request, configured: string | undefined): boolean {
	const secret = configured?.trim() ?? '';
	if (secret.length < MIN_SECRET_LENGTH) return false;
	const header = request.headers.get('authorization')?.trim() ?? '';
	if (!header.toLowerCase().startsWith('bearer ')) return false;
	const provided = Buffer.from(header.slice(7).trim(), 'utf8');
	const expected = Buffer.from(secret, 'utf8');
	return provided.length === expected.length && timingSafeEqual(provided, expected);
}
