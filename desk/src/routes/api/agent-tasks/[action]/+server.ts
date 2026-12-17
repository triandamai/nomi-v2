import { error, json } from '@sveltejs/kit';
import { body } from '$lib/server/api';
import { AgentTaskError, assignTask, completeTask, findTasks, linkPr, startTask, updateTask, type AgentCaller } from '$lib/server/agent-tasks';
import { ISSUE_STATUSES, type User } from '$lib/domain/types';
import type { RequestHandler } from './$types';

const str = (v: unknown) => (typeof v === 'string' ? v : undefined);

export const POST: RequestHandler = async ({ params, request, locals, url }) => {
	const b = await body(request);
	const caller: AgentCaller = {
		user: locals.user as User,
		agentName: str(b.agentName)?.trim().slice(0, 60) || locals.agentTokenName || 'Agent',
		origin: url.origin,
	};
	try {
		switch (params.action) {
			case 'find':
				return json({ tasks: await findTasks(caller, { query: str(b.query), projectKey: str(b.projectKey), mineOnly: b.mineOnly === true }) });
			case 'start':
				return json(await startTask(caller, { title: str(b.title) ?? '', description: str(b.description), issueKey: str(b.issueKey), branch: str(b.branch), projectKey: str(b.projectKey), createNew: b.createNew === true, note: str(b.note) }));
			case 'update': {
				const status = (['in_progress', 'review', 'blocked', 'done'] as const).find((x) => x === b.status);
				return json(await updateTask(caller, { issueKey: str(b.issueKey) ?? '', status, note: str(b.note), comment: str(b.comment) }));
			}
			case 'assign': {
				const status = ISSUE_STATUSES.find((x) => x === b.status);
				return json(await assignTask(caller, { issueKey: str(b.issueKey) ?? '', assignee: str(b.assignee) ?? '', status, note: str(b.note) }));
			}
			case 'link-pr': {
				const prState = (['draft', 'open', 'merged'] as const).find((x) => x === b.prState);
				return json(await linkPr(caller, { issueKey: str(b.issueKey) ?? '', prUrl: str(b.prUrl) ?? '', branch: str(b.branch), prState, prTitle: str(b.prTitle) }));
			}
			case 'complete':
				return json(await completeTask(caller, { issueKey: str(b.issueKey) ?? '', summary: str(b.summary) }));
			default:
				error(404, { message: 'Use start, update, assign, link-pr, complete or find.' });
		}
	} catch (e) {
		if (e instanceof AgentTaskError) error(e.status, { message: e.message });
		throw e;
	}
};
