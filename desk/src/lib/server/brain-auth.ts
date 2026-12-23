import { hasBearer } from './bearer';

export const hasBrainBearerToken = (request: Request, configured = process.env.DESK_BRAIN_TOKEN): boolean => hasBearer(request, configured);

export function isBrainReadRequest(pathname: string, method: string): boolean {
	if (method !== 'GET') return false;
	return (
		/^\/api\/brain\/(llms\.txt|llms-full\.txt|context\.json)\/?$/.test(pathname) ||
		/^\/api\/wiki(\/export\.md)?\/?$/.test(pathname)
	);
}
