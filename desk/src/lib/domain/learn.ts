export const LEARN_ICONS = ['page', 'prompt', 'playbook', 'guide', 'idea', 'target', 'rocket', 'chart', 'people', 'money', 'writing', 'star'] as const;
export type LearnIconName = (typeof LEARN_ICONS)[number];

export type LearnPageMeta = {
	id: number;
	parentId: number | null;
	title: string;
	icon: LearnIconName;
	position: number;
};

export type LearnPage = LearnPageMeta & {
	body: string;
	sourceUrl: string | null;
	version: number;
	updatedByName: string | null;
	createdAt: string;
	updatedAt: string;
};

export type LearnNode = { page: LearnPageMeta; children: LearnNode[] };

export const learnTitle = (page: Pick<LearnPageMeta, 'title'>) => page.title.trim() || 'Untitled';

export function learnParam(page: Pick<LearnPageMeta, 'id' | 'title'>): string {
	const words = page.title
		.toLowerCase()
		.replace(/[^a-z0-9\s-]/g, '')
		.trim()
		.replace(/[\s-]+/g, '-')
		.slice(0, 60)
		.replace(/^-+|-+$/g, '');
	return words ? `${words}-${page.id}` : String(page.id);
}

export const learnHref = (page: Pick<LearnPageMeta, 'id' | 'title'>) => `/learn/${learnParam(page)}`;

export function learnIdFromParam(param: string): number | null {
	const match = param.match(/(?:^|-)(\d{1,9})$/);
	return match ? Number(match[1]) : null;
}

export function learnTree(pages: LearnPageMeta[]): LearnNode[] {
	const nodes = new Map<number, LearnNode>(pages.map((page) => [page.id, { page, children: [] }]));
	const roots: LearnNode[] = [];
	for (const node of nodes.values()) {
		const parent = node.page.parentId === null ? undefined : nodes.get(node.page.parentId);
		(parent?.children ?? roots).push(node);
	}
	const order = (a: LearnNode, b: LearnNode) => a.page.position - b.page.position || a.page.id - b.page.id;
	for (const node of nodes.values()) node.children.sort(order);
	return roots.sort(order);
}

export function learnTrail(pages: LearnPageMeta[], id: number): LearnPageMeta[] {
	const byId = new Map(pages.map((page) => [page.id, page]));
	const trail: LearnPageMeta[] = [];
	let current = byId.get(id);
	while (current && !trail.includes(current)) {
		trail.unshift(current);
		current = current.parentId === null ? undefined : byId.get(current.parentId);
	}
	return trail;
}

export function findLearnPages(pages: LearnPageMeta[], query: string): LearnPageMeta[] {
	const words = query.toLowerCase().split(/\s+/).filter(Boolean);
	return pages.filter((page) => words.every((word) => learnTitle(page).toLowerCase().includes(word)));
}
