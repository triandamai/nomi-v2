import { m } from '$lib/paraglide/messages';

const VERBS: Record<string, () => string> = {
	write_file: m.work_writing,
	write_files: m.work_writing,
	edit_file: m.work_editing,
	delete_file: m.work_deleting,
	read_file: m.work_reading,
	read_guide: m.work_reading_guide,
	read_web_page: m.work_reading_page,
	list_files: m.work_listing,
	search_files: m.work_searching_files,
	web_search: m.work_searching_web,
	run_command: m.work_running,
	update_todos: m.work_listing_steps,
};
const TAKES_A_FILE = new Set(['write_file', 'write_files', 'edit_file', 'delete_file', 'read_file']);
const SAYS_IT_ALL = new Set(['run_command', 'update_todos', 'list_files']);

export const workVerb = (tool: string): string => VERBS[tool]?.() ?? m.phase_calling_tool({ tool: tool.replace(/[._]/g, ' ') });

export function fileLabel(path: string): string {
	const page = /(?:^|\/)routes\/(.*?)\/?\+page\.svelte$/.exec(path);
	if (!page) return path.split('/').at(-1) ?? path;
	const name = page[1]
		.split('/')
		.filter((part) => part && !/^[([]/.test(part))
		.at(-1)
		?.replace(/[-_]/g, ' ');
	return name ? name[0].toUpperCase() + name.slice(1) : m.work_home_page();
}

export function workLabel(tool: string, target?: string | null): string {
	const verb = workVerb(tool);
	if (!target || SAYS_IT_ALL.has(tool)) return verb;
	return TAKES_A_FILE.has(tool) ? `${verb} ${fileLabel(target)}` : `${verb}: ${target}`;
}
