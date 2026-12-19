import { json } from '@sveltejs/kit';
import { formatGitHubError, GitHubError, github, type GitHub } from './github';
import { ReleaseRefused } from './releases';

const NOT_CONNECTED = 'GitHub isn’t connected. Set DESK_GITHUB_TOKEN.';
export const GITHUB_REFUSED_STATUS = 424;

export async function releaseErrors(fn: () => Promise<Response>): Promise<Response> {
	try {
		return await fn();
	} catch (error) {
		if (error instanceof ReleaseRefused) return json({ message: error.message }, { status: 409 });
		if (error instanceof GitHubError) {
			if (error.rateLimited) {
				const retryAfter = error.resetAt !== null ? Math.max(1, Math.ceil((error.resetAt - Date.now()) / 1000)) : null;
				return json(
					{ message: error.message, rateLimited: true, ...(error.resetAt !== null ? { resetAt: error.resetAt } : {}) },
					{ status: 429, headers: retryAfter !== null ? { 'retry-after': String(retryAfter) } : undefined },
				);
			}
			return json({ message: formatGitHubError(error) }, { status: GITHUB_REFUSED_STATUS });
		}
		throw error;
	}
}

export async function withGitHub(fn: (gh: GitHub) => Promise<Response>): Promise<Response> {
	const gh = github();
	if (!gh) return json({ message: NOT_CONNECTED }, { status: 503 });
	return releaseErrors(() => fn(gh));
}
