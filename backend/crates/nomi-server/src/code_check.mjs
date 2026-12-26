import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { totalmem } from 'node:os';

const CHECKER = 'node_modules/svelte-check/bin/svelte-check';
const OWN_FOLDER = 'node_modules/.nomi-check';
const SILENT_MISTAKES = ['attribute_global_event_reference', 'non_reactive_update'];
const MEGABYTE = 1024 * 1024;
const NEXT_TO_THE_HEAP = 170;
const NOT_CHECKED = 3;

const LONG_TYPE = /'\{.{60,}?\}'/g;

const wrong = (file, line, says) => console.log(`WRONG ${JSON.stringify({ file, line, says: says.split('\n')[0].replace(LONG_TYPE, "'{…}'").slice(0, 300) })}`);

const number_in = (file, pattern) => {
	try {
		return Number(pattern.exec(readFileSync(file, 'utf8'))?.[1]);
	} catch {
		return NaN;
	}
};

const room = () => {
	const in_the_sandbox = number_in('/sys/fs/cgroup/memory.max', /^(\d+)/) - number_in('/sys/fs/cgroup/memory.stat', /^anon (\d+)/m);
	const on_the_machine = number_in('/proc/meminfo', /^MemAvailable:\s+(\d+)/m) * 1024;
	const known = [in_the_sandbox, on_the_machine].filter((bytes) => !Number.isNaN(bytes));
	return known.length ? Math.min(...known) : totalmem();
};

const without_every_icon = () => {
	const config = readFileSync('tsconfig.json', 'utf8');
	if (!config.includes('"$app/tsconfig"') || config.includes('"paths"')) return null;
	mkdirSync(OWN_FOLDER, { recursive: true });
	writeFileSync(`${OWN_FOLDER}/icons.d.ts`, "declare module '@lucide/svelte';\n");
	writeFileSync(`${OWN_FOLDER}/tsconfig.json`, JSON.stringify({ extends: '../../tsconfig.json', compilerOptions: { paths: { '@lucide/svelte': ['./icons.d.ts'] } }, files: ['./icons.d.ts'] }));
	return `${OWN_FOLDER}/tsconfig.json`;
};

const with_types = () => {
	if (!existsSync(CHECKER) || !existsSync('tsconfig.json')) return false;
	const smaller = without_every_icon();
	const heap = smaller ? 480 : 900;
	if (room() < (heap + NEXT_TO_THE_HEAP) * MEGABYTE) return false;
	const asked = ['--output', 'machine-verbose', '--threshold', 'error', '--tsconfig', smaller ?? 'tsconfig.json', '--compiler-warnings', SILENT_MISTAKES.map((code) => `${code}:error`).join(',')];
	const { stdout } = spawnSync(process.execPath, [`--max-old-space-size=${heap}`, CHECKER, ...asked], { encoding: 'utf8', maxBuffer: 64 * MEGABYTE });
	if (!/ COMPLETED /.test(stdout ?? '')) return false;
	for (const [, found] of stdout.matchAll(/^\d+ (\{.*\})$/gm)) {
		const { filename, start, message } = JSON.parse(found);
		wrong(filename, start.line + 1, message);
	}
	return true;
};

const one_file_at_a_time = async () => {
	const { compile } = await import('svelte/compiler');
	for (const path of readdirSync('src', { recursive: true }).filter((path) => path.endsWith('.svelte'))) {
		const file = `src/${path}`;
		try {
			const { warnings } = compile(readFileSync(file, 'utf8'), { filename: file, generate: false });
			for (const { code, start, message } of warnings) if (SILENT_MISTAKES.includes(code)) wrong(file, start?.line, message);
		} catch (mistake) {
			wrong(file, mistake.start?.line, mistake.message);
		}
	}
};

if (!existsSync('src') || !existsSync('node_modules/svelte')) process.exit(NOT_CHECKED);
if (!with_types()) await one_file_at_a_time();
