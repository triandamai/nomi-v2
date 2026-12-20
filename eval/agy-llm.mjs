#!/usr/bin/env node
/**
 * OpenAI-compatible HTTP bridge backed by the local Antigravity CLI (`agy`).
 *
 * Routes lightweight intent-router and memory-extraction calls to the fast model
 * profile and full specialist tool turns to the main model profile, enforcing
 * structured JSON output so Nomi's Rust orchestrator receives native tool_calls.
 */

import { spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { unlinkSync, writeFileSync } from 'node:fs';
import http from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const SIGN_IN_MESSAGE =
	"Antigravity CLI is not signed in. Run 'agy' once in your terminal to sign in, then verify with 'agy models'.";

function getAgyBin() {
	return process.env.AGY_BIN || '/Users/marioprasetyo/.local/bin/agy';
}

function getTimeoutMs() {
	return Number(process.env.AGY_TIMEOUT_MS || 180000);
}

function extractTextContent(content) {
	if (typeof content === 'string') return content;
	if (!Array.isArray(content)) return '';
	return content
		.filter((part) => part?.type === 'text' && typeof part.text === 'string')
		.map((part) => part.text)
		.join('\n');
}

function extractSystemText(messages = []) {
	return messages
		.filter((m) => m?.role === 'system')
		.map((m) => extractTextContent(m.content))
		.filter(Boolean)
		.join('\n');
}

/**
 * Select the fast or main model/effort profile for a chat completion payload.
 */
export function selectModelProfile(payload = {}, defaults = {}) {
	const {
		fastModel = 'gemini-4-hydrogen-low',
		mainModel = 'gemini-4-neon-high',
		fastEffort = '',
		mainEffort = '',
	} = defaults;

	const hasTools = Array.isArray(payload.tools) && payload.tools.length > 0;
	const maxTokens = Number(payload.max_tokens || 0);
	const systemText = extractSystemText(payload.messages || []);

	const isIntentRouter = !hasTools && maxTokens > 0 && maxTokens <= 64;
	const isMemoryExtractor =
		!hasTools && /memory extractor|nothing worth keeping|reply.*none/i.test(systemText);

	if (isIntentRouter || isMemoryExtractor) {
		return { model: fastModel, effort: fastEffort, tier: 'fast' };
	}

	return { model: mainModel, effort: mainEffort, tier: 'main' };
}

/**
 * Format OpenAI chat messages and optional tool schemas into a single `agy -p` prompt.
 */
export function formatPromptFromMessages(messages = [], tools = []) {
	const sections = [];

	for (const msg of messages) {
		const role = String(msg?.role || 'user').toUpperCase();
		const text = extractTextContent(msg?.content);

		if (msg?.role === 'assistant' && Array.isArray(msg.tool_calls) && msg.tool_calls.length > 0) {
			const formattedCalls = msg.tool_calls
				.map((tc) => `${tc?.function?.name || tc?.name}(${tc?.function?.arguments || '{}'})`)
				.join('; ');
			sections.push(`[ASSISTANT TOOL_CALLS]\n${formattedCalls}${text ? `\n${text}` : ''}`);
			continue;
		}

		if (msg?.role === 'tool') {
			const label = msg.name ? ` ${msg.name}` : '';
			const callId = msg.tool_call_id ? ` (${msg.tool_call_id})` : '';
			sections.push(`[TOOL RESULT${label}${callId}]\n${text}`);
			continue;
		}

		sections.push(`[${role}]\n${text}`);
	}

	const hasTools = Array.isArray(tools) && tools.length > 0;
	if (hasTools) {
		const toolSpecs = tools.map((t) => ({
			name: t?.function?.name || t?.name,
			description: t?.function?.description || t?.description || '',
			parameters: t?.function?.parameters || t?.parameters || { type: 'object', properties: {} },
		}));
		sections.push(`[AVAILABLE TOOLS]\n${JSON.stringify(toolSpecs, null, 2)}`);
		sections.push(
			'[OUTPUT CONTRACT]\nReturn JSON matching the schema. Use kind="tool_calls" with tool_calls=[{name, arguments_json}] when calling a tool, or kind="text" with content when replying directly to the user.',
		);
	} else {
		sections.push(
			'[OUTPUT CONTRACT]\nReturn JSON matching the schema with kind="text" and your exact response in content.',
		);
	}

	return sections.join('\n\n');
}

function buildOutputSchema(hasTools) {
	if (!hasTools) {
		return {
			type: 'object',
			properties: {
				kind: { type: 'string', enum: ['text'] },
				content: { type: 'string' },
			},
			required: ['kind', 'content'],
			additionalProperties: false,
		};
	}

	return {
		type: 'object',
		properties: {
			kind: { type: 'string', enum: ['text', 'tool_calls'] },
			content: { type: 'string' },
			tool_calls: {
				type: 'array',
				items: {
					type: 'object',
					properties: {
						name: { type: 'string' },
						arguments_json: { type: 'string' },
					},
					required: ['name', 'arguments_json'],
					additionalProperties: false,
				},
			},
		},
		required: ['kind'],
		additionalProperties: false,
	};
}

function parseJsonWithFallback(raw) {
	if (typeof raw !== 'string') return raw;
	const trimmed = raw.trim();
	try {
		return JSON.parse(trimmed);
	} catch {
		const fenced = trimmed.match(/```(?:json)?\s*([\s\S]*?)```/i);
		if (fenced) {
			return JSON.parse(fenced[1].trim());
		}
		const firstBrace = trimmed.indexOf('{');
		const lastBrace = trimmed.lastIndexOf('}');
		if (firstBrace !== -1 && lastBrace > firstBrace) {
			return JSON.parse(trimmed.slice(firstBrace, lastBrace + 1));
		}
		throw new Error(`Unable to parse JSON from agy output: ${trimmed.slice(0, 200)}`);
	}
}

function normalizeStructuredCandidate(candidate, usage) {
	if (!candidate || typeof candidate !== 'object') {
		throw new Error('agy structured output must be a JSON object');
	}

	if (candidate.kind === 'tool_calls') {
		if (!Array.isArray(candidate.tool_calls) || candidate.tool_calls.length === 0) {
			throw new Error('agy tool_calls output must include a non-empty tool_calls array');
		}
		const toolCalls = candidate.tool_calls.map((tc) => {
			const name = String(tc?.name || '').trim();
			if (!name) throw new Error('agy tool call entry is missing name');
			let argumentsJson = tc.arguments_json;
			if (typeof argumentsJson !== 'string') {
				if (typeof tc.arguments === 'string') argumentsJson = tc.arguments;
				else if (tc.arguments && typeof tc.arguments === 'object') argumentsJson = JSON.stringify(tc.arguments);
				else argumentsJson = '{}';
			}
			return { name, arguments_json: argumentsJson };
		});
		const out = { kind: 'tool_calls', tool_calls: toolCalls };
		if (usage) out.usage = usage;
		return out;
	}

	if (candidate.kind === 'text') {
		const out = { kind: 'text', content: typeof candidate.content === 'string' ? candidate.content : String(candidate.content ?? '') };
		if (usage) out.usage = usage;
		return out;
	}

	throw new Error(`Unsupported agy structured output kind: ${String(candidate.kind)}`);
}

/**
 * Parse structured `{ kind: 'text' | 'tool_calls', ... }` output from `agy --output-format json`.
 */
export function parseAgyStructuredOutput(stdout) {
	const parsed = typeof stdout === 'string' ? parseJsonWithFallback(stdout) : stdout;
	if (!parsed || typeof parsed !== 'object') {
		throw new Error('Empty or invalid agy output');
	}

	if (parsed.status === 'ERROR' || parsed.error) {
		throw new Error(String(parsed.error || 'agy returned ERROR status'));
	}

	if (parsed.kind === 'text' || parsed.kind === 'tool_calls') {
		return normalizeStructuredCandidate(parsed, parsed.usage);
	}

	const usage = parsed.usage && typeof parsed.usage === 'object' ? parsed.usage : undefined;
	if (parsed.structured_output && typeof parsed.structured_output === 'object') {
		return normalizeStructuredCandidate(parsed.structured_output, usage);
	}

	if (typeof parsed.response === 'string' && parsed.response.trim()) {
		const inner = parseJsonWithFallback(parsed.response);
		return normalizeStructuredCandidate(inner, usage);
	}

	if (typeof parsed.result === 'string' && parsed.result.trim()) {
		const inner = parseJsonWithFallback(parsed.result);
		return normalizeStructuredCandidate(inner, usage);
	}

	throw new Error('agy JSON envelope did not contain structured_output or response');
}

function spawnCommand(bin, args, timeoutMs) {
	return new Promise((resolve, reject) => {
		const child = spawn(bin, args, { stdio: ['ignore', 'pipe', 'pipe'] });
		let stdout = '';
		let stderr = '';
		let timedOut = false;

		const timer =
			timeoutMs > 0
				? setTimeout(() => {
						timedOut = true;
						child.kill('SIGTERM');
					}, timeoutMs)
				: null;

		child.stdout.on('data', (chunk) => {
			stdout += chunk;
		});
		child.stderr.on('data', (chunk) => {
			stderr += chunk;
		});
		child.on('error', (err) => {
			if (timer) clearTimeout(timer);
			reject(err);
		});
		child.on('close', (code) => {
			if (timer) clearTimeout(timer);
			if (timedOut) {
				reject(new Error(`agy command timed out after ${timeoutMs}ms`));
				return;
			}
			resolve({ exitCode: code ?? 1, stdout, stderr });
		});
	});
}

/**
 * Verify that the local Antigravity CLI is authenticated by running `agy models`.
 */
export async function checkAgyAuth(execFn) {
	const run =
		execFn ||
		(async () => spawnCommand(getAgyBin(), ['models'], Math.min(getTimeoutMs(), 30000)));

	try {
		const result = await run();
		const exitCode = typeof result?.exitCode === 'number' ? result.exitCode : 0;
		if (exitCode !== 0) {
			return {
				ok: false,
				message: SIGN_IN_MESSAGE,
				detail: (result?.stderr || result?.stdout || `exit code ${exitCode}`).trim(),
			};
		}
		return { ok: true, output: (result?.stdout || '').trim() };
	} catch (err) {
		return {
			ok: false,
			message: SIGN_IN_MESSAGE,
			detail: err?.message || String(err),
		};
	}
}

async function runAgyCli({ prompt, model, effort, schema }) {
	const schemaPath = join(tmpdir(), `agy-schema-${process.pid}-${randomUUID()}.json`);
	writeFileSync(schemaPath, JSON.stringify(schema), 'utf8');

	const args = [
		'-p',
		prompt,
		'--output-format',
		'json',
		'--json-schema',
		schemaPath,
		'--disable-slash-commands',
		'--model',
		model,
	];
	if (effort) {
		args.push('--effort', effort);
	}

	try {
		const result = await spawnCommand(getAgyBin(), args, getTimeoutMs());
		if (result.exitCode !== 0) {
			try {
				return parseAgyStructuredOutput(result.stdout);
			} catch (parseErr) {
				const detail = (result.stderr || result.stdout || parseErr.message).trim();
				throw new Error(`agy failed (exit ${result.exitCode}): ${detail}`);
			}
		}
		return parseAgyStructuredOutput(result.stdout);
	} finally {
		try {
			unlinkSync(schemaPath);
		} catch {}
	}
}

function writeJson(res, statusCode, payload) {
	res.writeHead(statusCode, { 'content-type': 'application/json' });
	res.end(JSON.stringify(payload));
}

function writeSseChunks(res, chunks) {
	res.writeHead(200, { 'content-type': 'text/event-stream', 'cache-control': 'no-cache' });
	for (const chunk of chunks) {
		res.write(`data: ${JSON.stringify(chunk)}\n\n`);
	}
	res.write('data: [DONE]\n\n');
	res.end();
}

function sendCompletionResponse(res, { stream, id, created, model, parsed, usage }) {
	const isToolCalls = parsed.kind === 'tool_calls';
	const openAiToolCalls = isToolCalls
		? parsed.tool_calls.map((tc, index) => ({
				id: `call_agy_${id}_${index}`,
				type: 'function',
				function: {
					name: tc.name,
					arguments: tc.arguments_json,
				},
			}))
		: null;

	if (stream) {
		const delta = isToolCalls
			? {
					role: 'assistant',
					content: null,
					tool_calls: openAiToolCalls.map((tc, index) => ({ index, ...tc })),
				}
			: { role: 'assistant', content: parsed.content };
		const finishReason = isToolCalls ? 'tool_calls' : 'stop';

		writeSseChunks(res, [
			{
				id,
				object: 'chat.completion.chunk',
				created,
				model,
				choices: [{ index: 0, delta, finish_reason: null }],
			},
			{
				id,
				object: 'chat.completion.chunk',
				created,
				model,
				choices: [{ index: 0, delta: {}, finish_reason: finishReason }],
				usage,
			},
		]);
		return;
	}

	const message = isToolCalls
		? { role: 'assistant', content: null, tool_calls: openAiToolCalls }
		: { role: 'assistant', content: parsed.content };

	writeJson(res, 200, {
		id,
		object: 'chat.completion',
		created,
		model,
		choices: [{ index: 0, message, finish_reason: isToolCalls ? 'tool_calls' : 'stop' }],
		usage,
	});
}

/**
 * Create an OpenAI-compatible HTTP server forwarding completions to `agyRunner`.
 */
export function createAgyLlmServer({
	agyRunner = runAgyCli,
	fastModel = 'gemini-4-hydrogen-low',
	mainModel = 'gemini-4-neon-high',
	fastEffort = '',
	mainEffort = '',
} = {}) {
	const stats = { requests: 0, toolCalls: [], promptTokens: 0, completionTokens: 0 };
	const profileDefaults = { fastModel, mainModel, fastEffort, mainEffort };
	const modelIds = [...new Set([fastModel, mainModel].filter(Boolean))];

	const server = http.createServer((req, res) => {
		const pathname = (req.url || '').split('?')[0];

		if (req.method === 'GET' && pathname === '/health') {
			writeJson(res, 200, { ok: true });
			return;
		}
		if (req.method === 'GET' && pathname === '/_stats') {
			writeJson(res, 200, stats);
			return;
		}
		if (req.method === 'POST' && pathname === '/_reset') {
			stats.requests = 0;
			stats.toolCalls = [];
			stats.promptTokens = 0;
			stats.completionTokens = 0;
			writeJson(res, 200, { ok: true });
			return;
		}
		if (req.method === 'GET' && pathname.endsWith('/models')) {
			writeJson(res, 200, {
				object: 'list',
				data: modelIds.map((id) => ({ id, object: 'model' })),
			});
			return;
		}
		if (req.method === 'POST' && pathname.endsWith('/chat/completions')) {
			let body = '';
			req.on('data', (chunk) => {
				body += chunk;
			});
			req.on('end', async () => {
				let payload = {};
				try {
					payload = JSON.parse(body || '{}');
				} catch {
					writeJson(res, 400, { error: { message: 'Invalid JSON' } });
					return;
				}

				stats.requests += 1;
				const requestId = `chatcmpl-agy-${stats.requests}`;
				const created = Math.floor(Date.now() / 1000);
				const messages = Array.isArray(payload.messages) ? payload.messages : [];
				const tools = Array.isArray(payload.tools) ? payload.tools : [];
				const stream = Boolean(payload.stream);
				const profile = selectModelProfile(payload, profileDefaults);
				const prompt = formatPromptFromMessages(messages, tools);
				const schema = buildOutputSchema(tools.length > 0);
				const responseModel = payload.model || profile.model;

				try {
					const rawResult = await agyRunner({
						prompt,
						model: profile.model,
						effort: profile.effort,
						schema,
						payload,
					});
					const parsed = parseAgyStructuredOutput(rawResult);
					const promptTokens =
						Number(parsed.usage?.input_tokens) || Math.max(10, Math.ceil(body.length / 4));
					const completionText =
						parsed.kind === 'tool_calls'
							? JSON.stringify(parsed.tool_calls)
							: parsed.content;
					const completionTokens =
						Number(parsed.usage?.output_tokens) ||
						Math.max(8, Math.ceil(completionText.length / 4));

					stats.promptTokens += promptTokens;
					stats.completionTokens += completionTokens;
					if (parsed.kind === 'tool_calls') {
						for (const tc of parsed.tool_calls) {
							stats.toolCalls.push(tc.name);
						}
					}

					sendCompletionResponse(res, {
						stream,
						id: requestId,
						created,
						model: responseModel,
						parsed,
						usage: {
							prompt_tokens: promptTokens,
							completion_tokens: completionTokens,
							total_tokens: promptTokens + completionTokens,
						},
					});
				} catch (err) {
					writeJson(res, 502, {
						error: { message: err?.message || 'Antigravity CLI runner failed' },
					});
				}
			});
			return;
		}

		writeJson(res, 404, { error: { message: 'Not found' } });
	});

	return { server, stats };
}

if (import.meta.url === pathToFileURL(process.argv[1] || '').href) {
	if (process.argv.includes('--check-auth')) {
		const auth = await checkAgyAuth();
		if (!auth.ok) {
			console.error(auth.message);
			process.exit(3);
		}
		console.log(auth.output || 'Antigravity CLI is authenticated.');
		process.exit(0);
	}

	const port = Number(process.env.AGY_LLM_PORT || 4010);
	const { server } = createAgyLlmServer({
		fastModel: process.env.AGY_FAST_MODEL || 'gemini-4-hydrogen-low',
		mainModel: process.env.AGY_MAIN_MODEL || 'gemini-4-neon-high',
		fastEffort: process.env.AGY_FAST_EFFORT ?? '',
		mainEffort: process.env.AGY_MAIN_EFFORT ?? '',
	});
	server.listen(port, '0.0.0.0', () => {
		console.log(`nomi-eval agy-llm listening on :${port}`);
	});
}
