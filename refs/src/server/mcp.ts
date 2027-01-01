import { callTool, isTool, toolsFor } from './mcp-tools';
import type { Caller } from './tool-answer';

const PROTOCOL_VERSIONS = ['2025-06-18', '2025-03-26', '2024-11-05'];

const INSTRUCTIONS = `A private library of designs to look at before you design. Every design in it is equal: there is no ranking.

Make a moodboard before you draw anything:
1. Say the idea of the brief in one sentence.
2. Call list_categories once.
3. Call search_refs at least three times, each from another side: the same type, the same feeling in another type, a way to build that carries the idea. When the brief names a style, such as minimalist or retro, give it as folder. Search in English with the categories. Keep local words such as warung or batik in text.
4. Look at the numbered picture, then call open_ref on the three to five that serve the idea best. At most two may come from the customer's own field.
5. For each, write what you take and what you skip. Take principles: proportion, rhythm, type, colour, structure.
6. Call make_moodboard with a short title for the direction and every design that fits it: 6, 12 or 23 fill a template. Make one board for each direction you propose.

The pictures belong to other people. Never copy a design, never put a picture from here in your work, and never publish or share one.

There is no limit on calls. Search again whenever the result does not fit.`;

const HOW_TO_ADD = `To add a design you found, call save_ref. Pick its categories with the rules in list_categories, and only those that are clearly true. A person on the team checks it before anyone can find it.`;

type Json = Record<string, unknown>;
type RpcError = { code: number; message: string };
export type RpcAnswer = { jsonrpc: '2.0'; id: string | number | null } & ({ result: unknown } | { error: RpcError });

class Refused extends Error {
	constructor(
		readonly code: number,
		message: string,
	) {
		super(message);
	}
}

const isObject = (value: unknown): value is Json => typeof value === 'object' && value !== null && !Array.isArray(value);

async function answer(method: string, params: Json, caller: Caller): Promise<unknown> {
	switch (method) {
		case 'initialize':
			return {
				protocolVersion: PROTOCOL_VERSIONS.find((version) => version === params.protocolVersion) ?? PROTOCOL_VERSIONS[0],
				capabilities: { tools: { listChanged: false } },
				serverInfo: { name: 'sora-refs', title: 'Sora references', version: '1.0.0' },
				instructions: caller.canAdd ? `${INSTRUCTIONS}\n\n${HOW_TO_ADD}` : INSTRUCTIONS,
			};
		case 'ping':
			return {};
		case 'tools/list':
			return { tools: toolsFor(caller) };
		case 'tools/call': {
			const name = String(params.name);
			if (!isTool(name)) throw new Refused(-32602, `There is no tool called "${name}".`);
			return callTool(name, isObject(params.arguments) ? params.arguments : {}, caller);
		}
		default:
			throw new Refused(-32601, `There is no method called "${method}".`);
	}
}

export async function answerMcp(message: unknown, caller: Caller): Promise<RpcAnswer | null> {
	const { jsonrpc, id: given, method, params } = isObject(message) ? message : {};
	const id = typeof given === 'string' || typeof given === 'number' ? given : null;
	if (jsonrpc !== '2.0' || typeof method !== 'string') return { jsonrpc: '2.0', id, error: { code: -32600, message: 'This is not a JSON-RPC 2.0 request.' } };
	if (id === null) return null;
	try {
		return { jsonrpc: '2.0', id, result: await answer(method, isObject(params) ? params : {}, caller) };
	} catch (problem) {
		if (problem instanceof Refused) return { jsonrpc: '2.0', id, error: { code: problem.code, message: problem.message } };
		console.error(problem);
		return { jsonrpc: '2.0', id, error: { code: -32603, message: 'Something went wrong on our side.' } };
	}
}
