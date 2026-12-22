import { spawnSync } from 'node:child_process';

const run = spawnSync('npx', ['svelte-check', '--tsconfig', './tsconfig.json', '--output', 'machine', '--threshold', 'warning'], { encoding: 'utf8' });
const problems = (run.stdout + run.stderr).split('\n').filter((line) => /\s(ERROR|WARNING)\s/.test(line));
const own = problems.filter((line) => !line.includes('"../frontend-new/'));
for (const line of own) console.log(line);
const errors = own.filter((line) => / ERROR /.test(line)).length;
const finished = /\sCOMPLETED\s/.test(run.stdout);
if (!finished) console.log(run.stdout + run.stderr);
console.log(`refs: ${errors} errors, ${own.length - errors} warnings (${problems.length - own.length} in the shared design system, checked by its own CI)`);
process.exit(errors || !finished ? 1 : 0);
