import { json } from '@sveltejs/kit';
import { boardAutomation } from '$lib/domain/agent-work';
import { body, invalid, requireAdmin } from '$lib/server/api';
import { sql } from '$lib/server/db';
import { getSettings, updateSettings } from '$lib/server/repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async () => json({ settings: boardAutomation(await getSettings()), webhookConfigured: Boolean(process.env.DESK_GITHUB_WEBHOOK_SECRET?.trim()) });

export const PUT: RequestHandler = async ({ request, locals }) => {
	requireAdmin(locals);
	const b = await body(request);
	const next = boardAutomation(await getSettings());
	if (typeof b.autoCreateUntrackedPr === 'boolean') next.autoCreateUntrackedPr = b.autoCreateUntrackedPr;
	if (typeof b.postShipLogOnMerge === 'boolean') next.postShipLogOnMerge = b.postShipLogOnMerge;
	if (typeof b.defaultProjectKey === 'string') {
		const key = b.defaultProjectKey.trim().toUpperCase();
		const [p] = await sql()`SELECT id FROM projects WHERE key = ${key} AND NOT archived`;
		if (!p) return invalid({ defaultProjectKey: `No project ${key}.` });
		next.defaultProjectKey = key;
	}
	await updateSettings({ boardAutomation: next });
	return json({ settings: next });
};
