// The desk uses the web app's design system straight from ../frontend-new/src/lib/ds. Those files
// (and its app.css) import packages such as @lucide/svelte and the Geist fonts, which Node and Vite
// look for next to them. Where frontend-new has no node_modules of its own (CI, Docker, a fresh
// worktree), point it at the desk's, which pins the same versions.
import { existsSync, lstatSync, mkdirSync, symlinkSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const desk = join(dirname(fileURLToPath(import.meta.url)), '..');
const target = join(desk, '..', 'frontend-new', 'node_modules');
const source = join(desk, 'node_modules');

let exists = false;
try {
	lstatSync(target);
	exists = true;
} catch {}
if (!exists && existsSync(join(desk, '..', 'frontend-new')) && existsSync(source)) {
	symlinkSync(relative(dirname(target), source), target, 'dir');
	console.log('linked frontend-new/node_modules → desk/node_modules');
}

// frontend-new/tsconfig.json extends .svelte-kit/tsconfig.json, which only exists after that app's
// own `svelte-kit sync`. The compiler reads it when it builds the shared .ts files, so give it a
// minimal one where it's missing (it's git-ignored; a real sync there replaces it).
const kitTsconfig = join(desk, '..', 'frontend-new', '.svelte-kit', 'tsconfig.json');
if (existsSync(join(desk, '..', 'frontend-new', 'tsconfig.json')) && !existsSync(kitTsconfig)) {
	mkdirSync(dirname(kitTsconfig), { recursive: true });
	writeFileSync(kitTsconfig, JSON.stringify({ compilerOptions: { target: 'esnext', module: 'esnext', moduleResolution: 'bundler', strict: true, verbatimModuleSyntax: true } }, null, '\t') + '\n');
	console.log('wrote a stub frontend-new/.svelte-kit/tsconfig.json');
}
