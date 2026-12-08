const FORM_TYPES = ['application/x-www-form-urlencoded', 'multipart/form-data', 'text/plain', 'application/x-sveltekit-formdata'];
const WRITES = new Set(['POST', 'PUT', 'PATCH', 'DELETE']);
const CLIENT_AUTHENTICATED = [/^\/oidc\/token\/?$/];

export function isCrossSiteForm(request: Request, url: URL): boolean {
	if (!WRITES.has(request.method)) return false;
	const type = (request.headers.get('content-type') ?? '').split(';', 1)[0].trim().toLowerCase();
	if (!FORM_TYPES.includes(type)) return false;
	if (CLIENT_AUTHENTICATED.some((p) => p.test(url.pathname))) return false;
	return request.headers.get('origin') !== url.origin;
}
