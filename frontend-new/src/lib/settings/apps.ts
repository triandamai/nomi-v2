import { m } from '$lib/paraglide/messages';

export type MyApp = { id: string; app: string; app_name: string; status: 'pending' | 'active' | 'attention'; created_at: string };
export type AppCategory = { slug: string; name: string; apps: number };
export type BrowsedApp = {
	slug: string;
	name: string;
	description: string;
	categories: string[];
	connectable: boolean;
	connection: MyApp | null;
};

export const APPS_SHOWN = 8;
export const APPS_MORE = 24;

const BUILT_IN: Record<string, string[]> = {
	google: ['gmail', 'google-docs', 'google-sheets', 'google-drive', 'google-calendar', 'googledocs', 'googlesheets', 'googledrive', 'googlecalendar'],
	github: ['github'],
	hevy: ['hevy'],
};
const COVERED = new Set(Object.values(BUILT_IN).flat());

const LINES: Record<string, () => string> = {
	notion: m.app_line_notion,
	slack: m.app_line_slack,
	telegram: m.app_line_telegram,
	trello: m.app_line_trello,
	figma: m.app_line_figma,
	airtable: m.app_line_airtable,
	shopify: m.app_line_shopify,
	linear: m.app_line_linear,
	outlook: m.app_line_outlook,
	discord: m.app_line_discord,
	hubspot: m.app_line_hubspot,
	stripe: m.app_line_stripe,
	zoom: m.app_line_zoom,
	supabase: m.app_line_supabase,
	posthog: m.app_line_posthog,
};
const LINE_MAX = 50;

function takeWhole(pieces: string[], between: string): string {
	let line = pieces[0];
	for (const piece of pieces.slice(1)) {
		if (line.length + between.length + piece.length > LINE_MAX) break;
		line += between + piece;
	}
	return line;
}

export function appLine(app: Pick<BrowsedApp, 'slug' | 'description'>): string | undefined {
	const own = LINES[app.slug];
	if (own) return own();
	const text = app.description.trim().replace(/\.$/, '');
	if (text.length <= LINE_MAX) return text || undefined;
	const parts = text.split(', ');
	return parts[0].length <= LINE_MAX ? takeWhole(parts, ', ') : `${takeWhole(parts[0].split(' '), ' ')}…`;
}

export const appIcon = (slug: string) => `/settings/connections/apps/${encodeURIComponent(slug)}/icon`;

export const notBuiltIn = (apps: BrowsedApp[]) => apps.filter((app) => !COVERED.has(app.slug));

export function builtInMatches(id: string, name: string, query: string): boolean {
	const wanted = query.trim().toLowerCase();
	return !wanted || name.toLowerCase().includes(wanted) || (BUILT_IN[id] ?? []).some((slug) => slug.replaceAll('-', ' ').includes(wanted.replaceAll('-', ' ')));
}
