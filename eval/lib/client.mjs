/**
 * Real Nomi HTTP API client for isolated release-gate and agent-benchmark runs.
 * Exercises the exact same endpoints used by frontend-new and native clients.
 */

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

export class NomiEvalClient {
	constructor(baseUrl) {
		this.baseUrl = baseUrl.replace(/\/+$/, '');
		this.token = null;
		this.account = null;
	}

	async request(path, { method = 'GET', body, auth = true, again = true } = {}) {
		const headers = { accept: 'application/json' };
		if (body !== undefined) headers['content-type'] = 'application/json';
		if (auth && this.token) headers.authorization = `Bearer ${this.token}`;
		const response = await fetch(`${this.baseUrl}${path}`, {
			method,
			headers,
			body: body !== undefined ? JSON.stringify(body) : undefined,
		});
		if (response.status === 401 && auth && again && this.account) {
			await this.signIn(this.account);
			return this.request(path, { method, body, auth, again: false });
		}
		const text = await response.text();
		let json = null;
		try {
			json = text ? JSON.parse(text) : null;
		} catch {
			json = null;
		}
		if (!response.ok) {
			throw new Error(`${method} ${path} failed (${response.status}): ${text.slice(0, 300)}`);
		}
		return { status: response.status, json, text };
	}

	async waitForHealth(timeoutMs = 90_000) {
		const deadline = Date.now() + timeoutMs;
		let lastErr = '';
		while (Date.now() < deadline) {
			try {
				const res = await fetch(`${this.baseUrl}/api/maintenance`);
				if (res.ok) return true;
				lastErr = `HTTP ${res.status}`;
			} catch (err) {
				lastErr = String(err?.message || err);
			}
			await sleep(1000);
		}
		throw new Error(`Nomi backend did not become healthy within ${timeoutMs}ms (${lastErr})`);
	}

	async getUsage() {
		const { json } = await this.request('/api/usage');
		const input = Number(json?.input_tokens ?? json?.total_input_tokens ?? 0);
		const output = Number(json?.output_tokens ?? json?.total_output_tokens ?? 0);
		return { prompt: input, completion: output, total: input + output };
	}

	async registerAdmin({ email, password, orgName = 'Nomi Eval Org' }) {
		const { json } = await this.request('/api/auth/register', {
			method: 'POST',
			auth: false,
			body: {
				email,
				password,
				org: { mode: 'create', name: orgName },
				language: 'id',
			},
		});
		if (!json?.access_token) {
			throw new Error(`POST /api/auth/register did not return access_token (is AUTH_EMAIL_CODES=off set?): ${JSON.stringify(json)}`);
		}
		this.token = json.access_token;
		return json;
	}

	async signIn({ email, password }) {
		const { json } = await this.request('/api/auth/login', { method: 'POST', auth: false, body: { email, password } });
		this.token = json.access_token;
		this.account = { email, password };
	}

	async configureDefaultModel({ label, provider, modelId, apiKey, baseUrl }) {
		await this.request('/api/llm/selection', {
			method: 'PUT',
			body: {
				kind: 'custom',
				label,
				provider,
				model_id: modelId,
				api_key: apiKey,
				base_url: baseUrl || null,
			},
		});
		return { label, provider, modelId };
	}

	async createSession() {
		const { json } = await this.request('/api/sessions', { method: 'POST', body: {} });
		return json.session_id || json.id;
	}

	async ownOrg() {
		const { json } = await this.request('/api/orgs');
		return (Array.isArray(json) ? json : json.orgs)[0].id;
	}

	async createProject() {
		const { json } = await this.request('/api/projects', { method: 'POST', body: { org_id: await this.ownOrg() } });
		return { sessionId: json.session_id, projectId: json.project_id };
	}

	async getProject(projectId) {
		const { json } = await this.request(`/api/projects/${projectId}`);
		return json;
	}

	async getJourney(projectId) {
		const { json } = await this.request(`/api/admin/journeys?days=1&project=${projectId}`);
		return json;
	}

	async isWorking(sessionId) {
		const [queue, activity] = await Promise.all([this.request(`/api/sessions/${sessionId}/queue`), this.listAgentActivity(sessionId)]);
		return queue.json.asks.length > 0 || activity.some((item) => item.status === 'pending' || item.status === 'processing');
	}

	async approvePending(sessionId) {
		const waiting = (await this.listMessages(sessionId)).filter((message) =>
			(message.content_blocks ?? []).some((block) => block.kind === 'approval_request' && (block.status ?? 'pending') === 'pending'),
		);
		for (const message of waiting) await this.approveMessage(sessionId, message.id, 'approve').catch(() => {});
		return waiting.length;
	}

	async previewBase(projectId) {
		const { json } = await this.request(`/api/projects/${projectId}/sandbox`);
		return `${this.baseUrl}/api/projects/${projectId}/${json.preview_url ? 'sandbox/preview' : 'preview'}`;
	}

	async sendMessage(sessionId, text) {
		const { json } = await this.request(`/api/sessions/${sessionId}/messages`, {
			method: 'POST',
			body: { text },
		});
		return json;
	}

	async upload(name, bytes) {
		const response = await fetch(`${this.baseUrl}/api/attachments`, {
			method: 'POST',
			headers: { authorization: `Bearer ${this.token}`, 'x-file-name': encodeURIComponent(name) },
			body: bytes,
		});
		if (!response.ok) throw new Error(`uploading ${name} failed (${response.status})`);
		return (await response.json()).reference;
	}

	async readFile(projectId, path) {
		const { json, text } = await this.request(`/api/projects/${projectId}/files/${path.split('/').map(encodeURIComponent).join('/')}`);
		return json?.content ?? text;
	}

	async listMessages(sessionId) {
		const { json } = await this.request(`/api/sessions/${sessionId}/messages`);
		return Array.isArray(json) ? json : json?.messages ?? [];
	}

	async getAgentStatus(sessionId) {
		const { json } = await this.request(`/api/sessions/${sessionId}/agent-status`);
		return json;
	}

	async listAgentActivity(sessionId) {
		const { json } = await this.request(`/api/sessions/${sessionId}/agent-activity`);
		return Array.isArray(json) ? json : json?.activities ?? json?.items ?? [];
	}

	async approveMessage(sessionId, messageId, decision = 'approve') {
		await this.request(`/api/sessions/${sessionId}/messages/${messageId}/approval`, {
			method: 'PUT',
			body: { decision },
		});
	}

	async getDesignStudio(sessionId) {
		const { json } = await this.request(`/api/sessions/${sessionId}/design`);
		return json;
	}

	async fetchPreviewFile(previewToken, filePath) {
		const encoded = filePath
			.split('/')
			.map((segment) => encodeURIComponent(segment))
			.join('/');
		const res = await fetch(`${this.baseUrl}/api/design/preview/${encodeURIComponent(previewToken)}/${encoded}`);
		if (!res.ok) return null;
		return res.text();
	}

	/**
	 * Sends a user prompt into a session and waits until the crew finishes its turn.
	 * Automatically approves tool-approval prompts when `autoApprove` is true.
	 */
	async runTurn(sessionId, text, { timeoutMs = 120_000, pollMs = 750, autoApprove = true } = {}) {
		const before = await this.listMessages(sessionId);
		const beforeIds = new Set(before.map((m) => m.id));
		const startedAt = Date.now();
		await this.sendMessage(sessionId, text);

		const approvedIds = new Set();
		const deadline = startedAt + timeoutMs;

		while (Date.now() < deadline) {
			await sleep(pollMs);
			const [messages, status] = await Promise.all([
				this.listMessages(sessionId),
				this.getAgentStatus(sessionId).catch(() => null),
			]);
			const newAssistant = messages.filter(
				(m) => !beforeIds.has(m.id) && (m.role === 'assistant' || !m.sender_identity_id),
			);

			const isPendingApprovalBlock = (b) =>
				(b?.type === 'approval_request' || b?.type === 'approval' || b?.kind === 'approval_request' || b?.kind === 'approval') &&
				(!b.status || b.status === 'pending');

			let justApproved = false;
			if (autoApprove) {
				for (const msg of newAssistant) {
					const blocks = Array.isArray(msg.content_blocks) ? msg.content_blocks : [];
					if (blocks.some(isPendingApprovalBlock) && !approvedIds.has(msg.id)) {
						approvedIds.add(msg.id);
						justApproved = true;
						await this.approveMessage(sessionId, msg.id, 'approve').catch(() => {});
					}
				}
			}
			if (justApproved) continue;

			const hasPendingApproval = newAssistant.some((msg) => {
				const blocks = Array.isArray(msg.content_blocks) ? msg.content_blocks : [];
				return blocks.some(isPendingApprovalBlock);
			});
			const finalReplies = newAssistant.filter((m) => !approvedIds.has(m.id));

			const active =
				status?.status === 'running' ||
				status?.status === 'thinking' ||
				status?.working === true ||
				(Array.isArray(status?.agents) && status.agents.some((a) => a.status === 'running'));

			if (!active && !hasPendingApproval && finalReplies.length > 0) {
				const last = finalReplies[finalReplies.length - 1];
				const activity = await this.listAgentActivity(sessionId).catch(() => []);
				return {
					durationMs: Date.now() - startedAt,
					reply: last,
					assistantMessages: newAssistant,
					allMessages: messages,
					activity,
					approvalsHandled: approvedIds.size,
				};
			}
		}

		throw new Error(`Turn timed out after ${timeoutMs}ms for session ${sessionId}`);
	}
}
