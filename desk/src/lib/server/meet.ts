const TIMEOUT_MS = 10_000;

export class CallError extends Error {
	constructor(
		message: string,
		public status = 503,
	) {
		super(message);
	}
}

type MeetSettings = { publicUrl: string; apiUrl: string; clientId: string; clientSecret: string };

function settings(): MeetSettings | null {
	const publicUrl = process.env.MEET_URL?.trim().replace(/\/+$/, '');
	const clientId = process.env.MEET_APP_CLIENT_ID?.trim();
	const clientSecret = process.env.MEET_APP_CLIENT_SECRET?.trim();
	if (!publicUrl || !clientId || !clientSecret) return null;
	const apiUrl = (process.env.MEET_API_URL?.trim() || publicUrl).replace(/\/+$/, '');
	return { publicUrl, apiUrl, clientId, clientSecret };
}

export const meetConfigured = () => settings() !== null;
export const meetPublicUrl = () => settings()?.publicUrl ?? null;

const UNREACHABLE = "Calls aren't available right now. Meet didn't respond.";

async function post(url: string, body: unknown, headers: Record<string, string> = {}): Promise<{ status: number; data: Record<string, unknown> }> {
	let res: Response;
	try {
		res = await fetch(url, {
			method: 'POST',
			headers: { 'content-type': 'application/json', accept: 'application/json', ...headers },
			body: JSON.stringify(body),
			signal: AbortSignal.timeout(TIMEOUT_MS),
		});
	} catch {
		throw new CallError(UNREACHABLE);
	}
	const data = (await res.json().catch(() => ({}))) as Record<string, unknown>;
	return { status: res.status, data };
}

export type MeetRoom = { id: string; slug: string; url: string };

export async function createMeetRoom(email: string): Promise<MeetRoom> {
	const s = settings();
	if (!s) throw new CallError('Calls are not set up on this Portal yet.');
	const base = `${s.apiUrl}/external-api/v1.0`;

	const token = await post(`${base}/application/token/`, { client_id: s.clientId, client_secret: s.clientSecret, grant_type: 'client_credentials', scope: email });
	if (token.status === 401 || token.status === 400) throw new CallError("Calls aren't set up correctly: Meet refused the Portal's credentials.");
	if (token.status === 403) throw new CallError("Meet doesn't allow calls for this email domain. Ask an admin to allow it on the Portal's Meet application.");
	if (token.status === 404) throw new CallError("Meet can't add new people yet. Ask an admin to turn on account creation for the Portal's Meet application.");
	const accessToken = typeof token.data.access_token === 'string' ? token.data.access_token : '';
	if (token.status >= 300 || !accessToken) throw new CallError(UNREACHABLE);

	const room = await post(`${base}/rooms/`, { access_level: 'trusted' }, { authorization: `Bearer ${accessToken}` });
	const id = room.data.id;
	const slug = room.data.slug;
	if (room.status >= 300 || typeof id !== 'string' || typeof slug !== 'string') throw new CallError(UNREACHABLE);
	return { id, slug, url: `${s.publicUrl}/${slug}` };
}
