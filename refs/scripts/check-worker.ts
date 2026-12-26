import { execFileSync } from 'node:child_process';
import { unstable_readConfig } from 'wrangler';
import { missingSettings } from './worker-settings.ts';

const HELP = "refs/README.md, 'Put it online'";
const config = unstable_readConfig({ config: 'wrangler.jsonc' });

function secretNames(): string[] {
	try {
		const list = execFileSync('npx', ['wrangler', 'secret', 'list', '--format', 'json'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
		return (JSON.parse(list) as { name: string }[]).map(({ name }) => name);
	} catch {
		console.error(`::error::Couldn't read the ${config.name} Worker's secrets. Set it up first: ${HELP}.`);
		process.exit(1);
	}
}

const missing = missingSettings(config, secretNames());
if (missing.length) {
	console.error(`::error::The ${config.name} Worker is missing: ${missing.join(', ')}. Set each with 'npx wrangler secret put <name>' in refs/ (${HELP}).`);
	process.exit(1);
}
console.log(`The ${config.name} Worker has every setting it needs.`);
