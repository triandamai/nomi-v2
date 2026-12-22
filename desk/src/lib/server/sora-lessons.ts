import type { ApprovedLesson, LessonStatus, NewLesson, SoraLesson } from '$lib/domain/sora-lessons';
import { sql } from './db';

const iso = (value: unknown) => (value instanceof Date ? value.toISOString() : null);

const toLesson = (row: Record<string, unknown>) =>
	({ ...row, created_at: iso(row.created_at), decided_at: iso(row.decided_at) }) as SoraLesson;

export async function listLessons(): Promise<SoraLesson[]> {
	const rows = await sql()`SELECT * FROM sora_lessons ORDER BY COALESCE(decided_at, created_at) DESC, id`;
	return rows.map(toLesson);
}

export async function approvedLessons(): Promise<ApprovedLesson[]> {
	const rows = await sql()`
		SELECT id, summary, vertical, modality, lesson_kind FROM sora_lessons
		WHERE status = 'approved' ORDER BY created_at, id`;
	return rows.map((row) => ({ ...row }) as ApprovedLesson);
}

export async function proposeLesson(lesson: NewLesson, proposedBy: string): Promise<boolean> {
	const added = await sql()`
		INSERT INTO sora_lessons (summary, proposed_summary, why, vertical, modality, lesson_kind, origin, proposed_by)
		VALUES (${lesson.summary}, ${lesson.summary}, ${lesson.why}, ${lesson.vertical}, ${lesson.modality}, ${lesson.lesson_kind}, ${lesson.origin}, ${proposedBy})
		ON CONFLICT DO NOTHING`;
	return added.count > 0;
}

export type Decision = { from: LessonStatus; status: LessonStatus; summary: string | null; decidedBy: string };
export type DecisionResult = { lesson: SoraLesson } | { decidedBy: string | null } | { problem: string } | null;

const saysTheSame = (thrown: unknown) => (thrown as { code?: string })?.code === '23505';

export async function decideLesson(id: string, decision: Decision): Promise<DecisionResult> {
	const db = sql();
	try {
		const [decided] = await db`
			UPDATE sora_lessons
			SET status = ${decision.status}, summary = COALESCE(${decision.summary}, summary), decided_by = ${decision.decidedBy}, decided_at = now()
			WHERE id = ${id} AND status = ${decision.from}
			RETURNING *`;
		if (decided) return { lesson: toLesson(decided) };
	} catch (thrown) {
		if (saysTheSame(thrown)) return { problem: 'Another lesson already says this.' };
		throw thrown;
	}
	const [current] = await db`SELECT decided_by FROM sora_lessons WHERE id = ${id}`;
	return current ? { decidedBy: current.decided_by } : null;
}
