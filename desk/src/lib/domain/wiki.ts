import type { WikiAudience, WikiPage, WikiSpace } from './types';

export type WikiSpaceMeta = {
	id: WikiSpace;
	label: string;
	track: 'non-technical' | 'technical';
	description: string;
};

export const WIKI_SPACES: WikiSpaceMeta[] = [
	{
		id: 'company',
		label: 'Company & Product',
		track: 'non-technical',
		description: 'Product promise, the 12 crew agents, brand voice, and stealth rules.',
	},
	{
		id: 'gtm',
		label: 'GTM & Operations',
		track: 'non-technical',
		description: 'Content rotation, release approvals for non-engineers, and legal basics.',
	},
	{
		id: 'design',
		label: 'Design & UX',
		track: 'non-technical',
		description: 'Code-first Design System v4, screenshot-captured /flows, and visual design language.',
	},
	{
		id: 'engineering',
		label: 'Engineering & Architecture',
		track: 'technical',
		description: 'Monorepo workspaces, local setup, CI quality gates, and AI agent workflows.',
	},
];

export const WIKI_AUDIENCES: { id: WikiAudience; label: string }[] = [
	{ id: 'everyone', label: 'Everyone' },
	{ id: 'non-technical', label: 'Non-technical' },
	{ id: 'technical', label: 'Technical' },
];

export type WikiAudienceFilter = 'all' | 'non-technical' | 'technical';

export function spaceMeta(space: WikiSpace): WikiSpaceMeta {
	return WIKI_SPACES.find((s) => s.id === space) ?? WIKI_SPACES[0];
}

export function audienceLabel(audience: WikiAudience): string {
	return WIKI_AUDIENCES.find((a) => a.id === audience)?.label ?? 'Everyone';
}

export function slugifyWikiTitle(raw: string): string {
	return raw
		.toLowerCase()
		.replace(/[^a-z0-9\s-]/g, '')
		.trim()
		.replace(/\s+/g, '-')
		.replace(/-+/g, '-')
		.slice(0, 80);
}

const SPACE_RANK: Record<WikiSpace, number> = {
	company: 0,
	gtm: 1,
	design: 2,
	engineering: 3,
};

export function sortWikiPages(pages: WikiPage[]): WikiPage[] {
	return [...pages].sort(
		(a, b) => SPACE_RANK[a.space] - SPACE_RANK[b.space] || a.position - b.position || a.id - b.id,
	);
}

export function filterWikiPages(pages: WikiPage[], audienceFilter: WikiAudienceFilter): WikiPage[] {
	if (audienceFilter === 'all') return pages;
	if (audienceFilter === 'non-technical') {
		return pages.filter((p) => p.audience === 'everyone' || p.audience === 'non-technical');
	}
	return pages.filter((p) => p.audience === 'technical' || p.audience === 'everyone');
}

export function searchWikiPages(pages: WikiPage[], query: string, audienceFilter: WikiAudienceFilter = 'all'): WikiPage[] {
	const scoped = sortWikiPages(filterWikiPages(pages, audienceFilter));
	const needle = query.trim().toLowerCase();
	if (!needle) return scoped;
	return scoped.filter((p) => {
		const space = spaceMeta(p.space).label;
		const hay = `${p.title} ${p.summary} ${space} ${p.audience} ${p.slug} ${p.body}`.toLowerCase();
		return hay.includes(needle);
	});
}

export function prevNextPages(pages: WikiPage[], currentSlug: string): { prev: WikiPage | null; next: WikiPage | null } {
	const ordered = sortWikiPages(pages);
	const idx = ordered.findIndex((p) => p.slug === currentSlug);
	if (idx === -1) return { prev: null, next: null };
	return {
		prev: idx > 0 ? ordered[idx - 1] : null,
		next: idx < ordered.length - 1 ? ordered[idx + 1] : null,
	};
}

export function renderWikiExportMarkdown(pages: WikiPage[], origin: string): string {
	const base = origin.replace(/\/$/, '');
	const ordered = sortWikiPages(pages);
	const lines: string[] = [
		'# Nomi Team Wiki — Complete Handbook',
		'',
		`Source: ${base}/wiki · Chapters: ${ordered.length}`,
		'',
	];

	for (const space of WIKI_SPACES) {
		const group = ordered.filter((p) => p.space === space.id);
		if (!group.length) continue;
		lines.push(`## Space: ${space.label}`, '', space.description, '');
		for (const page of group) {
			lines.push(
				`---`,
				'',
				`> Chapter: \`${page.slug}\` · Audience: \`${page.audience}\` · Updated: ${page.updatedAt}`,
				`URL: ${base}/wiki/${page.slug}`,
				'',
				page.body.trim(),
				'',
			);
		}
	}

	return lines.join('\n');
}
