export const LESSON_LENGTH = 280;
const WHY_LENGTH = 400;

export const LESSON_SUBJECTS = {
	general: 'Every design',
	fnb: 'Food and drink',
	clinic: 'Health',
	education: 'Education',
	ecommerce: 'Online shops',
	hospitality: 'Travel and stays',
	fintech: 'Finance',
	saas: 'Business tools',
	devtools: 'Developer tools',
} as const;

export const LESSON_MEDIA = { design: 'Screens', deck: 'Presentations', video: 'Videos', asset: 'Pictures' } as const;

const BRANDS = ['kopi teduh', 'nusa sehat', 'warung'];
const LESSON_KINDS = ['visual_qa_fix', 'self_fix', 'direction_win', 'feedback_resolved'] as const;

export type LessonStatus = 'pending' | 'approved' | 'declined';
export const isLessonStatus = (value: unknown): value is LessonStatus => value === 'pending' || value === 'approved' || value === 'declined';

export type NewLesson = {
	summary: string;
	why: string;
	vertical: keyof typeof LESSON_SUBJECTS;
	modality: keyof typeof LESSON_MEDIA;
	lesson_kind: (typeof LESSON_KINDS)[number];
	origin: string;
};

export type SoraLesson = NewLesson & {
	id: string;
	status: LessonStatus;
	proposed_by: string;
	decided_by: string | null;
	decided_at: string | null;
	created_at: string;
};

export type ApprovedLesson = Pick<SoraLesson, 'id' | 'summary' | 'vertical' | 'modality' | 'lesson_kind'>;

const tidy = (value: unknown) => (typeof value === 'string' ? value.replace(/\s+/g, ' ').trim() : '');

function oneOf<T extends string>(value: unknown, known: readonly T[], otherwise: T): T | null {
	if (value === undefined || value === '') return otherwise;
	return known.find((one) => one === value) ?? null;
}

export function lessonProblem(summary: string): string | null {
	if (!summary) return 'Write the lesson first.';
	if ([...summary].length > LESSON_LENGTH) return `Keep it under ${LESSON_LENGTH} characters.`;
	if (/https?:\/\//i.test(summary)) return 'Leave out links.';
	if (summary.includes('@')) return 'Leave out names and email addresses.';
	if (/(^|[^a-z0-9])rp[\s.\d]/i.test(summary)) return 'Leave out prices: a lesson has to fit every design.';
	if (BRANDS.some((brand) => summary.toLowerCase().includes(brand))) return 'Leave out brand names.';
	return null;
}

export function readLesson(raw: Record<string, unknown>): { lesson: NewLesson } | { problem: string } {
	const summary = tidy(raw.summary);
	const problem = lessonProblem(summary);
	if (problem) return { problem };
	const vertical = oneOf(raw.vertical, Object.keys(LESSON_SUBJECTS) as NewLesson['vertical'][], 'general');
	const modality = oneOf(raw.modality, Object.keys(LESSON_MEDIA) as NewLesson['modality'][], 'design');
	const lesson_kind = oneOf(raw.lesson_kind, LESSON_KINDS, 'visual_qa_fix');
	if (!vertical || !modality || !lesson_kind) return { problem: 'Choose a subject and medium Sora knows.' };
	return { lesson: { summary, why: tidy(raw.why).slice(0, WHY_LENGTH), vertical, modality, lesson_kind, origin: tidy(raw.origin).slice(0, 80) } };
}
