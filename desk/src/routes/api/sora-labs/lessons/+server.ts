import { error, json } from '@sveltejs/kit';
import { readLesson } from '$lib/domain/sora-lessons';
import { body } from '$lib/server/api';
import { listLessons, proposeLesson } from '$lib/server/sora-lessons';
import type { RequestHandler } from './$types';

const LESSONS_AT_ONCE = 200;

export const GET: RequestHandler = async ({ locals }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	return json({ lessons: await listLessons() });
};

export const POST: RequestHandler = async ({ locals, request }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const { lessons } = await body(request);
	if (!Array.isArray(lessons) || lessons.length > LESSONS_AT_ONCE) error(422, { message: `Send a list of up to ${LESSONS_AT_ONCE} lessons.` });

	const proposedBy = locals.agentTokenName ?? locals.user.name;
	const refused: { summary: string; problem: string }[] = [];
	let added = 0;
	let known = 0;
	for (const raw of lessons) {
		const read = readLesson(Object(raw));
		if ('problem' in read) refused.push({ summary: String(raw?.summary ?? ''), problem: read.problem });
		else if (await proposeLesson(read.lesson, proposedBy)) added += 1;
		else known += 1;
	}
	return json({ added, known, refused });
};
