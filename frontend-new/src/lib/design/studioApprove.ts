/** Approves a version of the chat's deck or video, as the person; whether it was kept. */
export async function approveVersion(sessionId: string, version: number, fetcher: typeof fetch = fetch): Promise<boolean> {
	const response = await fetcher(`/chat/${encodeURIComponent(sessionId)}/api/design/approval`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ version }) }).catch(() => null);
	return !!response?.ok;
}
