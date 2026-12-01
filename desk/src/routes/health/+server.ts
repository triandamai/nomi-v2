import { sql } from '$lib/server/db';

export async function GET() {
	await sql()`SELECT 1`;
	return new Response('ok', { headers: { 'cache-control': 'no-store' } });
}
