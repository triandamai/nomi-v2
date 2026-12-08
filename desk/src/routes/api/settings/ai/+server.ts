import { error, json } from '@sveltejs/kit';
import { z } from 'zod';
import { body, invalid, requireAdmin } from '$lib/server/api';
import { callGateway, fetchGatewayModels, gatewayConfigured, GatewayError, gatewayUrl } from '$lib/server/agent/gateway';
import { getPortalAiSettings, savePortalAiSettings } from '$lib/server/agent/portal-ai';
import { zodErrors } from '$lib/server/chat-validate';
import type { RequestHandler } from './$types';

const patchSchema = z.object({
	adminModelId: z.string().uuid().nullable().optional(),
	modelLabel: z.string().max(120).optional(),
	chatEnabled: z.boolean().optional(),
});

export const GET: RequestHandler = async ({ locals }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const configured = gatewayConfigured();
	const [settings, catalog] = await Promise.all([
		getPortalAiSettings(),
		configured ? fetchGatewayModels() : Promise.resolve(null),
	]);
	return json({
		configured,
		gatewayUrl: configured ? gatewayUrl() : '',
		isAdmin: locals.user.role === 'admin',
		settings,
		defaultModel: catalog?.default_model ?? null,
		models: catalog?.models ?? [],
	});
};

export const PATCH: RequestHandler = async ({ locals, request }) => {
	requireAdmin(locals);
	const parsed = patchSchema.safeParse(await body(request));
	if (!parsed.success) return invalid(zodErrors(parsed.error));
	const settings = await savePortalAiSettings({
		adminModelId: parsed.data.adminModelId,
		modelLabel: parsed.data.modelLabel,
		chatEnabled: parsed.data.chatEnabled,
	});
	return json({ settings });
};

export const POST: RequestHandler = async ({ locals }) => {
	requireAdmin(locals);
	if (!gatewayConfigured()) {
		error(503, { message: 'Nomi LLM gateway is not configured on this server (NOMI_API_URL + NOMI_SUPPORT_KEY).' });
	}
	const aiSettings = await getPortalAiSettings();
	const started = Date.now();
	try {
		const res = await callGateway({
			system: 'Reply with a single short sentence confirming you are online for Nomi Portal.',
			messages: [{ role: 'user', content: [{ type: 'text', text: 'Ping from Nomi Portal Settings.' }] }],
			tools: [],
			max_tokens: 80,
			admin_model_id: aiSettings.adminModelId ?? undefined,
		});
		const text = res.content.flatMap((b) => (b.type === 'text' ? [b.text] : [])).join(' ').trim();
		return json({
			ok: true,
			provider: res.model.provider,
			modelId: res.model.model_id,
			latencyMs: Date.now() - started,
			reply: text || 'Online.',
		});
	} catch (e) {
		if (e instanceof GatewayError) error(e.status || 502, { message: e.message });
		throw e;
	}
};
