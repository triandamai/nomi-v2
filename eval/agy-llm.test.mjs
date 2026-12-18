import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { after, before, describe, it } from 'node:test';
import {
	checkAgyAuth,
	createAgyLlmServer,
	formatPromptFromMessages,
	parseAgyStructuredOutput,
	selectModelProfile,
} from './agy-llm.mjs';

function parseSsePayloads(rawText) {
	return rawText
		.split('\n\n')
		.map((block) => block.trim())
		.filter(Boolean)
		.map((block) => block.replace(/^data:\s*/, ''))
		.filter((payload) => payload !== '[DONE]')
		.map((payload) => JSON.parse(payload));
}

describe('agy-llm helper functions', () => {
	it('routes intent-router (max_tokens <= 64, no tools) and memory-extraction calls to fast profile, and tool turns to main profile', () => {
		const defaults = {
			fastModel: 'flash',
			mainModel: 'pro',
			fastEffort: 'low',
			mainEffort: 'high',
		};

		const intentRoute = selectModelProfile(
			{
				max_tokens: 32,
				messages: [
					{ role: 'system', content: 'Classify the user intent into one agent label.' },
					{ role: 'user', content: 'Catat pengeluaran kopi Rp 35.000' },
				],
			},
			defaults,
		);
		assert.equal(intentRoute.model, 'flash');
		assert.equal(intentRoute.effort, 'low');

		const memoryExtract = selectModelProfile(
			{
				max_tokens: 256,
				messages: [
					{
						role: 'system',
						content: 'You are a memory extractor. If there is nothing worth keeping, reply with NONE.',
					},
					{ role: 'user', content: 'Halo pagi!' },
				],
			},
			defaults,
		);
		assert.equal(memoryExtract.model, 'flash');
		assert.equal(memoryExtract.effort, 'low');

		const fullToolTurn = selectModelProfile(
			{
				max_tokens: 2048,
				messages: [
					{ role: 'system', content: 'You are Sora, Nomi design specialist.' },
					{ role: 'user', content: 'Desainin hero section Kopi Teduh' },
				],
				tools: [{ type: 'function', function: { name: 'save_preview', parameters: {} } }],
			},
			defaults,
		);
		assert.equal(fullToolTurn.model, 'pro');
		assert.equal(fullToolTurn.effort, 'high');

		const smallTokensWithTools = selectModelProfile(
			{
				max_tokens: 64,
				messages: [{ role: 'user', content: 'Catat pengeluaran' }],
				tools: [{ type: 'function', function: { name: 'record_expense', parameters: {} } }],
			},
			defaults,
		);
		assert.equal(smallTokensWithTools.model, 'pro');
		assert.equal(smallTokensWithTools.effort, 'high');

		const builtInDefaultsFast = selectModelProfile({
			max_tokens: 32,
			messages: [{ role: 'user', content: 'halo' }],
		});
		assert.equal(builtInDefaultsFast.model, 'gemini-4-hydrogen-low');
		assert.equal(builtInDefaultsFast.effort, '');

		const builtInDefaultsMain = selectModelProfile({
			max_tokens: 1024,
			tools: [{ type: 'function', function: { name: 'save_preview', parameters: {} } }],
			messages: [{ role: 'user', content: 'design app' }],
		});
		assert.equal(builtInDefaultsMain.model, 'gemini-4-neon-high');
		assert.equal(builtInDefaultsMain.effort, '');
	});

	it('formats OpenAI messages and tool schemas into a single agy prompt', () => {
		const prompt = formatPromptFromMessages(
			[
				{ role: 'system', content: 'You are Nomi money agent.' },
				{ role: 'user', content: [{ type: 'text', text: 'Catat kopi Rp 35.000' }] },
				{
					role: 'assistant',
					content: null,
					tool_calls: [
						{
							id: 'call_1',
							type: 'function',
							function: { name: 'record_expense', arguments: '{"amount":35000}' },
						},
					],
				},
				{ role: 'tool', tool_call_id: 'call_1', name: 'record_expense', content: '{"ok":true}' },
			],
			[
				{
					type: 'function',
					function: {
						name: 'record_expense',
						description: 'Record an expense entry',
						parameters: { type: 'object', properties: { amount: { type: 'number' } } },
					},
				},
			],
		);

		assert.match(prompt, /You are Nomi money agent\./);
		assert.match(prompt, /Catat kopi Rp 35\.000/);
		assert.match(prompt, /record_expense/);
		assert.match(prompt, /"amount":35000/);
		assert.match(prompt, /"ok":true/);
	});

	it('parses direct structured JSON and agy --output-format json envelopes', () => {
		const directText = parseAgyStructuredOutput(JSON.stringify({ kind: 'text', content: 'Halo Nomi!' }));
		assert.deepEqual(directText, { kind: 'text', content: 'Halo Nomi!' });

		const directTools = parseAgyStructuredOutput(
			JSON.stringify({
				kind: 'tool_calls',
				tool_calls: [{ name: 'record_expense', arguments_json: '{"amount":35000}' }],
			}),
		);
		assert.deepEqual(directTools, {
			kind: 'tool_calls',
			tool_calls: [{ name: 'record_expense', arguments_json: '{"amount":35000}' }],
		});

		const envelopeOutput = parseAgyStructuredOutput(
			JSON.stringify({
				status: 'SUCCESS',
				response: '{"kind":"text","content":"ok"}',
				structured_output: { kind: 'text', content: 'ok' },
				usage: { input_tokens: 120, output_tokens: 15, total_tokens: 135 },
			}),
		);
		assert.equal(envelopeOutput.kind, 'text');
		assert.equal(envelopeOutput.content, 'ok');
		assert.deepEqual(envelopeOutput.usage, { input_tokens: 120, output_tokens: 15, total_tokens: 135 });

		assert.throws(
			() =>
				parseAgyStructuredOutput(
					JSON.stringify({
						status: 'ERROR',
						error: 'authentication required',
					}),
				),
			/authentication required/,
		);
	});
});

describe('agy-llm OpenAI-compatible HTTP bridge', () => {
	let server;
	let baseUrl;
	let calls = [];
	let nextStubReply = null;

	before(async () => {
		const created = createAgyLlmServer({
			fastModel: 'flash',
			mainModel: 'pro',
			fastEffort: 'low',
			mainEffort: 'high',
			agyRunner: async (input) => {
				calls.push(input);
				if (typeof nextStubReply === 'function') {
					return nextStubReply(input);
				}
				return nextStubReply || { kind: 'text', content: 'Default agy reply' };
			},
		});
		server = created.server;
		await new Promise((resolveListen) => server.listen(0, '127.0.0.1', resolveListen));
		const { port } = server.address();
		baseUrl = `http://127.0.0.1:${port}`;
	});

	after(() => server.close());

	it('serves GET /health, GET /_stats, POST /_reset, and GET /v1/models', async () => {
		const healthRes = await fetch(`${baseUrl}/health`);
		assert.equal(healthRes.status, 200);
		assert.deepEqual(await healthRes.json(), { ok: true });

		const modelsRes = await fetch(`${baseUrl}/v1/models`);
		assert.equal(modelsRes.status, 200);
		const modelsBody = await modelsRes.json();
		assert.equal(modelsBody.object, 'list');
		assert.ok(Array.isArray(modelsBody.data));
		assert.ok(modelsBody.data.some((m) => m.id === 'flash'));
		assert.ok(modelsBody.data.some((m) => m.id === 'pro'));

		calls = [];
		nextStubReply = { kind: 'text', content: 'Ping ok' };
		await fetch(`${baseUrl}/v1/chat/completions`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				model: 'nomi-eval',
				messages: [{ role: 'user', content: 'ping' }],
			}),
		});

		const statsBeforeReset = await fetch(`${baseUrl}/_stats`).then((r) => r.json());
		assert.equal(statsBeforeReset.requests, 1);
		assert.ok(statsBeforeReset.promptTokens > 0);
		assert.ok(statsBeforeReset.completionTokens > 0);

		const resetRes = await fetch(`${baseUrl}/_reset`, { method: 'POST' });
		assert.equal(resetRes.status, 200);
		assert.deepEqual(await resetRes.json(), { ok: true });

		const statsAfterReset = await fetch(`${baseUrl}/_stats`).then((r) => r.json());
		assert.equal(statsAfterReset.requests, 0);
		assert.deepEqual(statsAfterReset.toolCalls, []);
		assert.equal(statsAfterReset.promptTokens, 0);
		assert.equal(statsAfterReset.completionTokens, 0);
	});

	it('handles non-streaming text replies and routes intent/memory vs tool turns', async () => {
		calls = [];
		await fetch(`${baseUrl}/_reset`, { method: 'POST' });

		nextStubReply = { kind: 'text', content: 'money' };
		const intentRes = await fetch(`${baseUrl}/v1/chat/completions`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				model: 'custom-model',
				max_tokens: 16,
				messages: [
					{ role: 'system', content: 'Return only the specialist label.' },
					{ role: 'user', content: 'Catat pengeluaran makan Rp 50.000' },
				],
			}),
		}).then((r) => r.json());

		assert.equal(intentRes.object, 'chat.completion');
		assert.equal(intentRes.choices[0].finish_reason, 'stop');
		assert.equal(intentRes.choices[0].message.role, 'assistant');
		assert.equal(intentRes.choices[0].message.content, 'money');
		assert.equal(calls[0].model, 'flash');
		assert.equal(calls[0].effort, 'low');

		nextStubReply = { kind: 'text', content: 'NONE' };
		await fetch(`${baseUrl}/v1/chat/completions`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				model: 'custom-model',
				max_tokens: 300,
				messages: [
					{ role: 'system', content: 'Memory extractor: if nothing worth keeping, reply NONE.' },
					{ role: 'user', content: 'Oke terima kasih' },
				],
			}),
		});
		assert.equal(calls[1].model, 'flash');
		assert.equal(calls[1].effort, 'low');
	});

	it('converts structured tool_calls JSON output into OpenAI tool_calls response with finish_reason="tool_calls"', async () => {
		calls = [];
		await fetch(`${baseUrl}/_reset`, { method: 'POST' });

		nextStubReply = {
			kind: 'tool_calls',
			tool_calls: [
				{
					name: 'save_preview',
					arguments_json: '{"title":"Kopi Teduh","kind":"design"}',
				},
			],
		};

		const body = await fetch(`${baseUrl}/v1/chat/completions`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				model: 'nomi-sora',
				max_tokens: 4096,
				messages: [{ role: 'user', content: 'Buatkan preview desain Kopi Teduh' }],
				tools: [{ type: 'function', function: { name: 'save_preview', parameters: { type: 'object' } } }],
			}),
		}).then((r) => r.json());

		assert.equal(calls[0].model, 'pro');
		assert.equal(calls[0].effort, 'high');
		assert.equal(body.choices[0].finish_reason, 'tool_calls');
		assert.equal(body.choices[0].message.role, 'assistant');
		assert.equal(body.choices[0].message.content, null);
		assert.equal(body.choices[0].message.tool_calls.length, 1);
		assert.equal(body.choices[0].message.tool_calls[0].type, 'function');
		assert.equal(body.choices[0].message.tool_calls[0].function.name, 'save_preview');
		assert.equal(body.choices[0].message.tool_calls[0].function.arguments, '{"title":"Kopi Teduh","kind":"design"}');
		assert.ok(body.choices[0].message.tool_calls[0].id);

		const stats = await fetch(`${baseUrl}/_stats`).then((r) => r.json());
		assert.deepEqual(stats.toolCalls, ['save_preview']);
	});

	it('streams SSE chunks with data: [DONE] for both plain text and tool_calls', async () => {
		nextStubReply = { kind: 'text', content: 'Desain sudah siap ditinjau.' };
		const textRes = await fetch(`${baseUrl}/v1/chat/completions`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				model: 'nomi-sora',
				stream: true,
				messages: [{ role: 'user', content: 'Halo Sora' }],
			}),
		});
		assert.equal(textRes.status, 200);
		assert.match(textRes.headers.get('content-type') || '', /text\/event-stream/);
		const rawTextSse = await textRes.text();
		assert.match(rawTextSse, /data: \[DONE\]/);

		const textChunks = parseSsePayloads(rawTextSse);
		assert.equal(textChunks[0].object, 'chat.completion.chunk');
		assert.equal(textChunks[0].choices[0].delta.role, 'assistant');
		assert.equal(textChunks[0].choices[0].delta.content, 'Desain sudah siap ditinjau.');
		assert.equal(textChunks[1].choices[0].finish_reason, 'stop');

		nextStubReply = {
			kind: 'tool_calls',
			tool_calls: [{ name: 'record_expense', arguments_json: '{"amount":35000}' }],
		};
		const toolRes = await fetch(`${baseUrl}/v1/chat/completions`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				model: 'nomi-money',
				stream: true,
				messages: [{ role: 'user', content: 'Catat kopi Rp 35.000' }],
				tools: [{ type: 'function', function: { name: 'record_expense', parameters: { type: 'object' } } }],
			}),
		});
		assert.equal(toolRes.status, 200);
		const rawToolSse = await toolRes.text();
		assert.match(rawToolSse, /data: \[DONE\]/);

		const toolChunks = parseSsePayloads(rawToolSse);
		assert.equal(toolChunks[0].choices[0].delta.role, 'assistant');
		assert.equal(toolChunks[0].choices[0].delta.content, null);
		assert.equal(toolChunks[0].choices[0].delta.tool_calls[0].index, 0);
		assert.equal(toolChunks[0].choices[0].delta.tool_calls[0].function.name, 'record_expense');
		assert.equal(toolChunks[0].choices[0].delta.tool_calls[0].function.arguments, '{"amount":35000}');
		assert.equal(toolChunks[1].choices[0].finish_reason, 'tool_calls');
	});
});

describe('agy-llm --check-auth handling', () => {
	it('returns failure with sign-in instructions when agy models fails', async () => {
		const okResult = await checkAgyAuth(async () => ({ exitCode: 0, stdout: 'gemini-4-neon-high', stderr: '' }));
		assert.equal(okResult.ok, true);

		const failResult = await checkAgyAuth(async () => ({ exitCode: 1, stdout: '', stderr: 'not signed in' }));
		assert.equal(failResult.ok, false);
		assert.match(failResult.message, /Antigravity CLI is not signed in/);
		assert.match(failResult.message, /agy models/);
	});

	it('exits non-zero cleanly with sign-in message when invoked with --check-auth and agy models fails', () => {
		const scriptPath = fileURLToPath(new URL('./agy-llm.mjs', import.meta.url));
		const proc = spawnSync(process.execPath, [scriptPath, '--check-auth'], {
			env: { ...process.env, AGY_BIN: '/usr/bin/false' },
			encoding: 'utf8',
		});

		assert.notEqual(proc.status, 0);
		const output = `${proc.stdout || ''}\n${proc.stderr || ''}`;
		assert.match(output, /Antigravity CLI is not signed in\. Run 'agy' once in your terminal to sign in, then verify with 'agy models'\./);
	});
});
