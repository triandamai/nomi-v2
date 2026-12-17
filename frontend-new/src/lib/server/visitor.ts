import { createHmac, randomBytes } from 'node:crypto';
import { env } from '$env/dynamic/private';

let processSecret: Buffer | undefined;

function secret(): string | Buffer {
	if (env.ANALYTICS_VISITOR_SECRET) return env.ANALYTICS_VISITOR_SECRET;
	processSecret ??= randomBytes(32);
	return processSecret;
}

export function dailyVisitorId(address: string, userAgent: string, now: Date = new Date()): string {
	const day = now.toISOString().slice(0, 10);
	return createHmac('sha256', secret()).update(`${day}\n${address}\n${userAgent}`).digest('hex');
}
