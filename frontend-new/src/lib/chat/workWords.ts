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
	list_project_media: m.work_listing,
	search_files: m.work_searching_files,
	web_search: m.work_searching_web,
	run_command: m.work_running,
	update_todos: m.work_listing_steps,
	ensure_dev_mode: m.work_starting_app,
	get_preview_url: m.work_opening_app,
	create_workspace_checkpoint: m.work_saving_version,
	restore_workspace_checkpoint: m.work_restoring_version,
	publish_project: m.work_publishing,
	rename_project: m.work_naming_app,
	rename_chat: m.work_naming_chat,
	build_ready: m.work_checking_result,
	open_app_page: m.work_looking_at_page,
	ask_user: m.work_asking,
	read_plan: m.work_reading_plan,
	write_plan: m.work_writing_plan,
	find_tools: m.work_finding_way,
	ask_agent: m.work_asking_crew,
	post_crew_note: m.work_crew_note,
	add_attachment: m.work_adding_file,
	generate_image: m.work_making_image,
	make_pictures: m.work_making_pictures,
	make_file: m.work_making_file,
	show: m.work_showing,
	complete_task: m.work_closing_task,
	run_background_task: m.work_running,
	list_background_tasks: m.work_running,
	cancel_background_task: m.work_running,
	describe_backend: m.work_checking_data,
	apply_migrations: m.work_preparing_data,
	deploy_functions: m.work_preparing_service,
};
const TAKES_A_FILE = new Set(['write_file', 'write_files', 'edit_file', 'delete_file', 'read_file']);
const SAYS_WHICH = new Set(['read_guide', 'read_web_page', 'open_app_page', 'search_files', 'web_search', 'rename_project', 'rename_chat', 'make_file']);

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
	if (!target) return verb;
	if (TAKES_A_FILE.has(tool)) return `${verb} ${fileLabel(target)}`;
	return SAYS_WHICH.has(tool) || !(tool in VERBS) ? `${verb}: ${target}` : verb;
}
