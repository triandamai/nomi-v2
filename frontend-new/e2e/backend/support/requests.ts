import { randomUUID } from 'node:crypto';
import { api, type Account } from './accounts';
import { nameProject, seedPendingApproval, seedPublishRequest, seedReply } from './seed';

async function made<T>(response: Promise<Response>): Promise<T> {
	const answer = await response;
	if (!answer.ok) throw new Error(`${answer.url}: ${answer.status} ${await answer.text()}`);
	return (await answer.json()) as T;
}

export const homeOf = async (account: Account) => (await made<{ orgs: { id: string }[] }>(api(account, '/api/orgs'))).orgs[0].id;

export async function invite(from: Account, to: Account, role = 'member'): Promise<string> {
	return (await made<{ code: string }>(api(from, `/api/orgs/${await homeOf(from)}/invites`, { method: 'POST', body: JSON.stringify({ email: to.email, role }) }))).code;
}

export async function makeProject(owner: Account, name: string): Promise<string> {
	const { project_id } = await made<{ project_id: string }>(api(owner, '/api/projects', { method: 'POST', body: JSON.stringify({ org_id: await homeOf(owner) }) }));
	await nameProject(project_id, name);
	return project_id;
}

export async function askToMove(from: Account, to: Account, project: string, name: string): Promise<void> {
	await made(api(from, `/api/projects/${project}/transfer`, { method: 'POST', body: JSON.stringify({ target_org_id: await homeOf(to), confirm_name: name }) }));
}

export async function askApproval(account: Account, ask: { description: string; tool?: string; agent?: string; input: Record<string, unknown> }): Promise<{ session: string; message: string }> {
	const { session_id: id } = await made<{ session_id: string }>(api(account, '/api/sessions', { method: 'POST' }));
	const message = await seedReply(id, {
		content: '',
		agent: ask.agent ?? 'Tara',
		blocks: [{ kind: 'approval_request', id: randomUUID(), tool_name: ask.tool ?? 'gmail.send', description: ask.description, input: ask.input, status: 'pending', decided_at: null }],
	});
	await seedPendingApproval(id, account.email, message);
	return { session: id, message };
}

export async function askToPublish(owner: Account, member: Account, project: string, note: string, files: string[] = []): Promise<string> {
	const code = await invite(owner, member);
	await made(api(member, `/api/invites/${code}/accept`, { method: 'POST' }));
	return seedPublishRequest(project, member.email, note, files);
}
