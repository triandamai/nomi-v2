import type { PortalAiSettings, Settings } from '$lib/domain/types';
import { sql } from '../db';

export const DEFAULT_PORTAL_AI: PortalAiSettings = {
	adminModelId: null,
	modelLabel: '',
	chatEnabled: true,
};

export async function getPortalAiSettings(): Promise<PortalAiSettings> {
	const [row] = await sql()`SELECT value FROM settings WHERE id = 1`;
	const s = (row?.value as Settings | undefined)?.portalAi;
	if (!s) return { ...DEFAULT_PORTAL_AI };
	return {
		adminModelId: typeof s.adminModelId === 'string' && s.adminModelId.trim() ? s.adminModelId.trim() : null,
		modelLabel: typeof s.modelLabel === 'string' ? s.modelLabel : '',
		chatEnabled: s.chatEnabled !== false,
	};
}

export async function savePortalAiSettings(patch: Partial<PortalAiSettings>): Promise<PortalAiSettings> {
	const db = sql();
	const [row] = await db`SELECT value FROM settings WHERE id = 1`;
	const currentSettings = (row?.value ?? {}) as Record<string, unknown>;
	const prev = await getPortalAiSettings();
	const next: PortalAiSettings = {
		adminModelId: patch.adminModelId === undefined ? prev.adminModelId : patch.adminModelId || null,
		modelLabel: patch.modelLabel === undefined ? prev.modelLabel : patch.modelLabel,
		chatEnabled: patch.chatEnabled === undefined ? prev.chatEnabled : Boolean(patch.chatEnabled),
	};
	const merged = { ...currentSettings, portalAi: next };
	await db`UPDATE settings SET value = ${db.json(merged as never)} WHERE id = 1`;
	return next;
}
