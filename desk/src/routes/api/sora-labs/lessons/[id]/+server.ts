import { error, json } from '@sveltejs/kit';
import { isLessonStatus, lessonProblem } from '$lib/domain/sora-lessons';
import { body } from '$lib/server/api';
import { decideLesson } from '$lib/server/sora-lessons';
import type { RequestHandler } from './$types';

const UUID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i;

export const PATCH: RequestHandler = async ({ locals, params, request }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	if (locals.agentTokenId) error(403, { message: 'A person decides what Sora learns. Open Sora Labs in Portal.' });
	if (!UUID.test(params.id)) error(404, { message: 'That lesson isn’t here any more.' });

	const change = await body(request);
	if (!isLessonStatus(change.from) || !isLessonStatus(change.status)) error(422, { message: 'Approve or decline the lesson.' });
	const summary = typeof change.summary === 'string' ? change.summary.replace(/\s+/g, ' ').trim() : null;
	const problem = summary === null ? null : lessonProblem(summary);
	if (problem) error(422, { message: problem });

	const result = await decideLesson(params.id, { from: change.from, status: change.status, summary, decidedBy: locals.user.name });
	if (!result) error(404, { message: 'That lesson isn’t here any more.' });
	if ('problem' in result) error(409, { message: result.problem });
	if ('decidedBy' in result) error(409, { message: `${result.decidedBy ?? 'Someone'} already decided this one.` });
	return json(result);
};
