import { json } from '@sveltejs/kit';
import { recordKeyUse } from '$server/agent-keys';
import { answerMcp, type RpcAnswer } from '$server/mcp';
import type { RequestHandler } from './$types';

const problem = (code: number, message: string) => ({ jsonrpc: '2.0', id: null, error: { code, message } });
const onlyPost: RequestHandler = () => json(problem(-32000, 'This address answers POST only.'), { status: 405, headers: { Allow: 'POST' } });

export const POST: RequestHandler = async ({ request, url }) => {
	const [, key] = request.headers.get('authorization')?.match(/^Bearer (\S+)$/i) ?? [];
	const agent = key ? await recordKeyUse(key) : null;
	if (!agent) {
		return json(problem(-32001, 'Send a working key from the People page: Authorization: Bearer refs_…'), { status: 401, headers: { 'WWW-Authenticate': 'Bearer realm="sora-refs"' } });
	}
	const caller = { ...agent, origin: url.origin };
	let body: unknown;
	try {
		body = await request.json();
	} catch {
		return json(problem(-32700, 'The body is not JSON.'), { status: 400 });
	}
	if (!Array.isArray(body) || !body.length) {
		const answer = await answerMcp(body, caller);
		return answer ? json(answer) : new Response(null, { status: 202 });
	}
	const answers: RpcAnswer[] = [];
	for (const message of body) {
		const answer = await answerMcp(message, caller);
		if (answer) answers.push(answer);
	}
	return answers.length ? json(answers) : new Response(null, { status: 202 });
};

export const GET = onlyPost;
export const DELETE = onlyPost;
