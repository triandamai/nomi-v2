import type { TurnReply, TurnRequest } from './loop';

/**
 * Nomi's LLM gateway: one model turn on the model configured in Nomi Admin. The desk holds a
 * support key (created in Nomi Admin → Support), never a provider key.
 */
export const gatewayUrl = () => (process.env.NOMI_API_URL ?? '').replace(/\/+$/, '');
export const gatewayKey = () => process.env.NOMI_SUPPORT_KEY ?? '';
export const gatewayConfigured = () => /^https?:\/\//.test(gatewayUrl()) && gatewayKey().startsWith('nsk_');

export class GatewayError extends Error {
	constructor(public status: number, message: string) {
		super(message);
	}
}

export type GatewayModelOption = {
	id: string;
	label: string;
	provider: string;
	model_id: string;
	is_default: boolean;
};

export type GatewayModelsResponse = {
	default_model: { provider: string; model_id: string };
	models: GatewayModelOption[];
};

export async function fetchGatewayModels(signal?: AbortSignal): Promise<GatewayModelsResponse | null> {
	if (!gatewayConfigured()) return null;
	try {
		const res = await fetch(`${gatewayUrl()}/api/support/v1/llm/models`, {
			method: 'GET',
			headers: { authorization: `Bearer ${gatewayKey()}` },
			signal: signal ?? AbortSignal.timeout(15_000),
		});
		if (!res.ok) return null;
		return (await res.json()) as GatewayModelsResponse;
	} catch {
		return null;
	}
}

export async function callGateway(req: TurnRequest, signal?: AbortSignal): Promise<TurnReply> {
	let res: Response;
	const payload = req.admin_model_id ? req : { system: req.system, messages: req.messages, tools: req.tools, max_tokens: req.max_tokens };
	try {
		res = await fetch(`${gatewayUrl()}/api/support/v1/llm/turn`, {
			method: 'POST',
			headers: { 'content-type': 'application/json', authorization: `Bearer ${gatewayKey()}` },
			body: JSON.stringify(payload),
			signal: signal ?? AbortSignal.timeout(180_000),
		});
	} catch {
		throw new GatewayError(0, 'Nomi’s server can’t be reached right now. Try again in a minute.');
	}
	if (res.ok) return (await res.json()) as TurnReply;
	const detail = (await res.text().catch(() => '')).slice(0, 300);
	if (res.status === 401) throw new GatewayError(401, 'The desk’s Nomi support key is missing, wrong or revoked. An admin can create one in Nomi Admin → Support.');
	if (res.status === 502) throw new GatewayError(502, 'The model set in Nomi Admin couldn’t answer right now. Try again shortly, or check the model in Nomi Admin.');
	throw new GatewayError(res.status, `Nomi’s server refused the request (${res.status}). ${detail}`);
}
