import { createServer } from 'node:http';
import { attachWsProxy } from './ws-proxy/ws-proxy.js';
import { handleUpload } from './ws-proxy/upload-proxy.js';
import { handleSiteReport } from './ws-proxy/site-report-proxy.js';
import { handlePreviewHost } from './ws-proxy/preview-host.js';
import { handleOneClickUnsubscribe } from './ws-proxy/unsubscribe-proxy.js';

// SvelteKit adapter-node defaults BODY_SIZE_LIMIT to 512K unless overridden before handler loads.
process.env.BODY_SIZE_LIMIT = process.env.BODY_SIZE_LIMIT ?? 'Infinity';
const { handler } = await import('./build/handler.js');

const port = process.env.PORT ?? 3000;
const host = process.env.HOST ?? '0.0.0.0';

// Attachment uploads skip SvelteKit (and its request size limit) and stream to the backend; a
// published site's reports skip it too (it reads no body that comes without a content type), and so
// does a mail app's one-click unsubscribe (a form from no origin, which its CSRF check refuses).
// A workspace's preview host never reaches Nomi's own pages.
const server = createServer((req, res) => {
	if (!handlePreviewHost(req, res) && !handleUpload(req, res) && !handleSiteReport(req, res) && !handleOneClickUnsubscribe(req, res)) handler(req, res);
});
attachWsProxy(server);

server.listen(port, host, () => {
	console.log(`listening on http://${host}:${port}`);
});

for (const signal of ['SIGTERM', 'SIGINT']) {
	process.on(signal, () => {
		server.closeAllConnections?.();
		process.exit(0);
	});
}
