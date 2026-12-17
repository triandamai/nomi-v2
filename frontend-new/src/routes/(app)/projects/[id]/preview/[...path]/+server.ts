import { apiUrl } from '$lib/server/api';
import { openPreview } from '$lib/server/previewGrant';
import type { RequestHandler } from './$types';

// The frame opens `preview/~<grant>/`: redirecting it to drop the slash would send the page's
// relative links (`style.css`, `app.js`) one folder up.
export const trailingSlash = 'ignore';

/**
 * The project's own files, as the workspace's preview frame loads them (index.html, then what it
 * asks for, relative to it). They're code Koda wrote, so each document runs sandboxed, in an
 * origin of its own: its scripts run, but never as this app (its cookies, pages and actions),
 * however the file is opened. A sandboxed page sends no sign-in cookie, so the address carries a
 * grant for this project (`previewGrant.ts`); without one, or with someone else's, nothing is read.
 */
const PREVIEW_BRIDGE = `<script>(function(){if(window.parent===window)return;var muteUntil=0,lastMove=0,lastScroll=0,lastRx,lastRy;var m=location.pathname.match(/^(\\/projects\\/[^/]+\\/preview\\/~[^/]+)/);var base=m?m[1]:'';function curPath(){var p=base&&location.pathname.indexOf(base)===0?location.pathname.slice(base.length)||'/':location.pathname;return p+location.search+location.hash;}function emit(force){if(Date.now()<muteUntil)return;try{window.parent.postMessage({type:'nomi:preview-state',scrollX:window.scrollX||0,scrollY:window.scrollY||0,path:curPath(),rx:lastRx,ry:lastRy,force:!!force},'*');}catch(_){}}window.addEventListener('scroll',function(){var n=Date.now();if(n-lastScroll<80)return;lastScroll=n;emit(false);},{passive:true});window.addEventListener('pointermove',function(e){var n=Date.now();if(n-lastMove<80)return;lastMove=n;lastRx=Math.min(1,Math.max(0,e.clientX/Math.max(1,window.innerWidth)));lastRy=Math.min(1,Math.max(0,e.clientY/Math.max(1,window.innerHeight)));emit(false);},{passive:true});window.addEventListener('hashchange',function(){emit(true);});window.addEventListener('popstate',function(){emit(true);});['pushState','replaceState'].forEach(function(k){var orig=history[k];if(typeof orig==='function'){history[k]=function(){var r=orig.apply(this,arguments);emit(true);return r;};}});window.addEventListener('message',function(e){var d=e.data;if(!d||d.type!=='nomi:preview-sync')return;muteUntil=Date.now()+260;if(typeof d.path==='string'&&d.path&&d.path!==curPath()){if(d.path[0]==='#'){location.hash=d.path;}else if(d.path[0]==='/'){var target=base+d.path;if(location.pathname+location.search+location.hash!==target)location.assign(target);}}if(typeof d.scrollX==='number'||typeof d.scrollY==='number'){window.scrollTo(typeof d.scrollX==='number'?d.scrollX:window.scrollX,typeof d.scrollY==='number'?d.scrollY:window.scrollY);}});emit(true);})();</script>`;

export const GET: RequestHandler = async (event) => {
	const [first = '', ...rest] = event.params.path.split('/');
	const token = first.startsWith('~') && event.params.path.includes('/') ? openPreview(first.slice(1), event.params.id) : null;
	if (!token || rest.some((segment) => segment === '.' || segment === '..')) return new Response(null, { status: 403 });
	const id = encodeURIComponent(event.params.id);
	const path = rest.filter(Boolean).map(encodeURIComponent).join('/');
	const response = await event.fetch(apiUrl(path ? `/api/projects/${id}/preview/${path}` : `/api/projects/${id}/preview`), { headers: { Authorization: `Bearer ${token}` } }).catch(() => new Response(null, { status: 503 }));
	const contentType = response.headers.get('content-type') ?? 'application/octet-stream';
	const headers = new Headers({
		'content-type': contentType,
		'cache-control': 'no-store',
		'content-security-policy': 'sandbox allow-scripts',
		'x-content-type-options': 'nosniff',
		'referrer-policy': 'no-referrer',
	});
	if (response.ok && contentType.toLowerCase().includes('text/html')) {
		const html = await response.text();
		const bodyClose = html.lastIndexOf('</body>');
		const injected = bodyClose >= 0 ? `${html.slice(0, bodyClose)}${PREVIEW_BRIDGE}${html.slice(bodyClose)}` : `${html}${PREVIEW_BRIDGE}`;
		return new Response(injected, { status: response.status, headers });
	}
	return new Response(response.body, { status: response.status, headers });
};
