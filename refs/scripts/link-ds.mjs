import { existsSync, lstatSync, mkdirSync, symlinkSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const app = join(dirname(fileURLToPath(import.meta.url)), '..');
const web = join(app, '..', 'frontend-new');
const webModules = join(web, 'node_modules');
const appModules = join(app, 'node_modules');
const webTsconfig = join(web, '.svelte-kit', 'tsconfig.json');

const isPresent = (path) => lstatSync(path, { throwIfNoEntry: false }) !== undefined;

if (existsSync(web) && existsSync(appModules) && !isPresent(webModules)) {
	symlinkSync(relative(web, appModules), webModules, 'dir');
}

if (existsSync(join(web, 'tsconfig.json')) && !existsSync(webTsconfig)) {
	mkdirSync(dirname(webTsconfig), { recursive: true });
	const compilerOptions = { target: 'esnext', module: 'esnext', moduleResolution: 'bundler', strict: true, verbatimModuleSyntax: true };
	writeFileSync(webTsconfig, JSON.stringify({ compilerOptions }, null, '\t') + '\n');
}
