import { afterEach, describe, expect, it } from 'vitest';
import { overwriteGetLocale } from '$lib/paraglide/runtime';
import { fileLabel, workLabel, workVerb } from './workWords';

const TOOLS = ['write_file', 'write_files', 'edit_file', 'delete_file', 'read_file', 'list_files', 'search_files', 'web_search', 'read_web_page', 'run_command', 'read_guide', 'update_todos', 'something_new'];
const KODA_TOOLS = ['read_guide', 'list_files', 'list_project_media', 'read_file', 'search_files', 'write_files', 'write_file', 'add_attachment', 'edit_file', 'delete_file', 'run_command', 'ensure_dev_mode', 'get_preview_url', 'create_workspace_checkpoint', 'restore_workspace_checkpoint', 'publish_project', 'rename_project', 'build_ready', 'open_app_page', 'complete_task', 'show', 'rename_chat', 'make_file', 'run_background_task', 'list_background_tasks', 'cancel_background_task', 'ask_agent', 'post_crew_note', 'update_todos', 'ask_user', 'read_plan', 'find_tools', 'read_web_page', 'generate_image', 'write_plan', 'describe_backend', 'apply_migrations', 'deploy_functions'];

afterEach(() => overwriteGetLocale(() => 'en'));

describe('what the crew is doing, in words', () => {
	it('has its own words in both languages', () => {
		for (const tool of TOOLS) {
			overwriteGetLocale(() => 'en');
			const en = workVerb(tool);
			overwriteGetLocale(() => 'id');
			const id = workVerb(tool);
			expect(en).toBeTruthy();
			expect(id).not.toBe(en);
			expect(id).not.toContain('_');
		}
	});

	it('never shows the name of a tool Koda builds with', () => {
		overwriteGetLocale(() => 'id');
		for (const tool of KODA_TOOLS) expect(workVerb(tool), tool).not.toMatch(/^Memakai/);
		expect(workLabel('rename_project', 'Kasir Kopi Teduh')).toBe('Memberi nama aplikasi: Kasir Kopi Teduh');
		expect(workLabel('open_app_page', '/laporan')).toBe('Melihat halaman: /laporan');
		expect(workLabel('get_preview_url', 'https://sandbox.test')).toBe('Membuka aplikasi');
	});

	it('calls a page by its name', () => {
		expect(fileLabel('src/routes/keranjang/+page.svelte')).toBe('Keranjang');
		expect(fileLabel('src/routes/(app)/laporan-harian/+page.svelte')).toBe('Laporan harian');
		expect(fileLabel('src/routes/menu/[id]/+page.svelte')).toBe('Menu');
	});

	it('calls the first page the home page, and anything else by its file name', () => {
		expect(fileLabel('src/routes/+page.svelte')).toBe('the home page');
		expect(fileLabel('src/lib/components/Nav.svelte')).toBe('Nav.svelte');
		expect(fileLabel('src/routes/menu/+page.server.ts')).toBe('+page.server.ts');
	});

	it('says what and which, in one line', () => {
		overwriteGetLocale(() => 'id');
		expect(workLabel('write_files', 'src/routes/keranjang/+page.svelte')).toBe('Menulis Keranjang');
		expect(workLabel('run_command', 'npm run build')).toBe('Menjalankan perintah');
		expect(workLabel('web_search', 'harga kopi susu')).toBe('Mencari di web: harga kopi susu');
	});
});
