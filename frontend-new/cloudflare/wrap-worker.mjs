// Wraps SvelteKit's generated Cloudflare worker with our raw HTTP/WebSocket proxy layer
// right after `DEPLOY_TARGET=cloudflare vite build` completes.
import { existsSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const entryPath = join(root, '.svelte-kit/cloudflare/worker-entry.js');
const innerPath = join(root, '.svelte-kit/cloudflare/_sveltekit-worker.js');

if (!existsSync(entryPath)) {
	console.error(`Expected SvelteKit Cloudflare worker at ${entryPath}`);
	process.exit(1);
}

renameSync(entryPath, innerPath);
writeFileSync(
	entryPath,
	`import sveltekitWorker from './_sveltekit-worker.js';\nimport { createCloudflareHandler } from '../../cloudflare/proxy.js';\n\nexport default createCloudflareHandler(sveltekitWorker);\n`,
);
