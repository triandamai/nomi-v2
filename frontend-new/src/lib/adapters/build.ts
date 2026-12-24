export type BuildMode = 'build' | 'plan';
export type BuildOrder = 'build_first' | 'relay';
export type SendWhen = 'next' | 'after';
export type Taken = 'now' | 'next' | 'after';

export type ProjectModes = { build_order: BuildOrder; chat_mode: BuildMode };

export type PlanPageStatus = 'todo' | 'building' | 'done' | 'left_out';
export type PlanPageItem = { id: string; name: string; detail: string | null; status: PlanPageStatus; why: string | null };
export type PlanLook = { summary: string; colors: string[]; font: string | null };
export type PlanExisting = { changes: string[]; stays: string[]; data: string };
export type PlanParts = {
	purpose: string;
	pages: PlanPageItem[];
	data: string;
	look: PlanLook | null;
	not_included: string[];
	assumed: string[];
	technical: string;
	existing: PlanExisting | null;
};

export type BuildReady = { version: number; first: boolean; pages: { name: string; path: string }[]; leftOut: string[]; problems: string[] };
export type PreviewReadyEvent = { version: number; ok: boolean };

type Raw = Record<string, unknown>;

const isRecord = (value: unknown): value is Raw => typeof value === 'object' && value !== null && !Array.isArray(value);
const text = (value: unknown): string => (typeof value === 'string' ? value : '');
const textOrNull = (value: unknown): string | null => text(value).trim() || null;
const texts = (value: unknown): string[] => (Array.isArray(value) ? value.filter((one): one is string => typeof one === 'string' && one.trim() !== '') : []);
const records = (value: unknown): Raw[] => (Array.isArray(value) ? value.filter(isRecord) : []);

const STATUSES: PlanPageStatus[] = ['todo', 'building', 'done', 'left_out'];

export function planParts(value: unknown): PlanParts | null {
	if (!isRecord(value)) return null;
	const { look, existing } = value;
	return {
		purpose: text(value.purpose),
		pages: records(value.pages)
			.filter((page) => text(page.name).trim())
			.map((page) => ({ id: text(page.id), name: text(page.name), detail: textOrNull(page.detail), status: STATUSES.find((one) => one === page.status) ?? 'todo', why: textOrNull(page.why) })),
		data: text(value.data),
		look: isRecord(look) ? { summary: text(look.summary), colors: texts(look.colors), font: textOrNull(look.font) } : null,
		not_included: texts(value.not_included),
		assumed: texts(value.assumed),
		technical: text(value.technical),
		existing: isRecord(existing) ? { changes: texts(existing.changes), stays: texts(existing.stays), data: text(existing.data) } : null,
	};
}

export function buildReady(value: Raw): BuildReady {
	return {
		version: typeof value.version === 'number' ? value.version : 0,
		first: value.first === true,
		pages: records(value.pages).flatMap((page) => (text(page.name).trim() ? [{ name: text(page.name), path: text(page.path) || '/' }] : [])),
		leftOut: texts(value.left_out),
		problems: texts(value.problems),
	};
}

export function previewReady(value: unknown): PreviewReadyEvent | null {
	if (!isRecord(value) || value.kind !== 'PreviewReady' || typeof value.version !== 'number' || typeof value.ok !== 'boolean') return null;
	return { version: value.version, ok: value.ok };
}

export const projectModes = (value: { build_order?: unknown; chat_mode?: unknown } | null | undefined): ProjectModes => ({
	build_order: value?.build_order === 'build_first' ? 'build_first' : 'relay',
	chat_mode: value?.chat_mode === 'plan' ? 'plan' : 'build',
});
