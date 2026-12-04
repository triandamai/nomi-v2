import { m } from '$lib/paraglide/messages';

/** What `/projects/:id/summary` says of a presentation. */
export type MadeSummary = { slides: number | null; version: number | null; versions: number; approved: number | null };

/** Its slides, versions and files as the detail panel shows them; what isn't known is left to the panel's dash. */
export function madeFacts(summary: MadeSummary): { size?: string; versions?: string; files: string } {
	return {
		...(summary.slides !== null && { size: m.projects_deck_size({ count: String(summary.slides) }) }),
		...(summary.version !== null && {
			versions: summary.approved === summary.version ? m.projects_versions_approved({ count: String(summary.versions), version: String(summary.version) }) : m.projects_versions({ count: String(summary.versions), version: String(summary.version) }),
		}),
		files: m.projects_files_none(),
	};
}
