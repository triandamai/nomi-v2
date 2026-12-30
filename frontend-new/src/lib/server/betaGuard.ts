const ALLOWED_EXACT = new Set([
	'/beta-closed',
	'/settings/legal/export',
	'/sign-out',
	'/sign-in',
	'/verify',
	'/forgot-password',
	'/reset-password',
	'/waitlist',
	'/manifesto',
	'/legal',
	'/docs',
	'/terms',
	'/privacy',
	'/maintenance',
	'/health',
	'/robots.txt',
	'/sitemap.xml',
	'/admin',
]);

const ALLOWED_PREFIXES = [
	'/_app/',
	'/admin/',
	'/auth/',
	'/waitlist/',
	'/legal/',
	'/docs/',
	'/preferences/',
	'/hooks/sites/',
];

const PROJECT_EXPORT = /^\/projects\/[^/]+\/export$/;

export function isBetaClosedAllowedPath(pathname: string): boolean {
	if (ALLOWED_EXACT.has(pathname)) return true;
	if (PROJECT_EXPORT.test(pathname)) return true;
	return ALLOWED_PREFIXES.some((prefix) => pathname.startsWith(prefix));
}
