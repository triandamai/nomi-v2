import { sql } from '$server/db';

export const GET = async () => {
	await sql()`SELECT 1`;
	return new Response('ok');
};
