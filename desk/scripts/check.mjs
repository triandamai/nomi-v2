// svelte-check for the desk's own code. It also walks into the shared design system in
// ../frontend-new, which frontend-new's own CI checks with its own config; those diagnostics are
// left out here so a difference in tooling there never blocks the desk.
import { spawnSync } from 'node:child_process';

const r = spawnSync('npx', ['svelte-check', '--tsconfig', './tsconfig.json', '--output', 'machine', '--threshold', 'warning'], { encoding: 'utf8' });
const lines = (r.stdout + r.stderr).split('\n').filter((l) => /\s(ERROR|WARNING)\s/.test(l));
const own = lines.filter((l) => !l.includes('"../frontend-new/'));
for (const l of own) console.log(l);
const errors = own.filter((l) => / ERROR /.test(l)).length;
console.log(`desk: ${errors} errors, ${own.length - errors} warnings (${lines.length - own.length} in the shared design system skipped)`);
process.exit(errors ? 1 : 0);
