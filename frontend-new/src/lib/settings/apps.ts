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

export const appIcon = (slug: string) => `/settings/connections/apps/${encodeURIComponent(slug)}/icon`;

export const notBuiltIn = (apps: BrowsedApp[]) => apps.filter((app) => !COVERED.has(app.slug));

export function builtInMatches(id: string, name: string, query: string): boolean {
	const wanted = query.trim().toLowerCase();
	return !wanted || name.toLowerCase().includes(wanted) || (BUILT_IN[id] ?? []).some((slug) => slug.replaceAll('-', ' ').includes(wanted.replaceAll('-', ' ')));
}
