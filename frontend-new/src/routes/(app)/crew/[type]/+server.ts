import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const rawType = event.params.type;
	const type = encodeURIComponent(rawType);
	const [soulRes, permsRes, versionsRes, agentsRes] = await Promise.all([
		apiFetch(event, `/api/agents/${type}/soul`).catch(() => null),
		apiFetch(event, `/api/agents/${type}/permissions`).catch(() => null),
		apiFetch(event, `/api/agents/${type}/soul/versions`).catch(() => null),
		apiFetch(event, '/api/agents').catch(() => null),
	]);
	if (!soulRes) {
		return json({ error: "Couldn't load instructions right now. Try again." }, { status: 503 });
	}
	if (!soulRes.ok) {
		return json(
			{ error: "Couldn't load this crew's instructions." },
			{ status: soulRes.status === 404 ? 404 : 500 },
		);
	}
	const soul = (await soulRes.json().catch(() => ({ text: '', version: 0 }))) as {
		text?: string;
		version?: number;
	};
	const permissions = permsRes?.ok
		? ((await permsRes.json().catch(() => [])) as unknown[])
		: [];
	const versionsPayload = versionsRes?.ok
		? ((await versionsRes.json().catch(() => ({ versions: [] }))) as { versions?: unknown[] })
		: { versions: [] };
	let enabled = true;
	if (agentsRes?.ok) {
		const listed = (await agentsRes.json().catch(() => ({ agents: [] }))) as {
			agents?: { agent_type?: string; enabled?: boolean }[];
		};
		const match = listed.agents?.find((item) => item.agent_type === rawType);
		if (match && typeof match.enabled === 'boolean') {
			enabled = match.enabled;
		}
	}
	return json({
		text: soul.text ?? '',
		version: soul.version ?? 0,
		enabled,
		permissions: Array.isArray(permissions) ? permissions : [],
		versions: Array.isArray(versionsPayload.versions) ? versionsPayload.versions : [],
	});
};

export const PATCH: RequestHandler = async (event) => {
	const type = encodeURIComponent(event.params.type);
	const body = (await event.request.json().catch(() => null)) as {
		enabled?: unknown;
		permissions?: unknown;
		rollbackVersion?: unknown;
	} | null;
	if (!body || typeof body !== 'object') {
		return json({ error: 'Check your changes and try again.' }, { status: 400 });
	}

	if (typeof body.enabled === 'boolean') {
		const res = await apiFetch(event, `/api/agents/${type}`, {
			method: 'PUT',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ enabled: body.enabled }),
		}).catch(() => null);
		if (!res) {
			return json({ error: "Couldn't reach Nomi right now. Check your connection and try again." }, { status: 503 });
		}
		if (!res.ok) {
			return json(
				{ error: res.status === 400 ? "This crew can't be paused." : "Couldn't update crew status right now." },
				{ status: res.status === 400 ? 400 : 500 },
			);
		}
		const data = await res.json().catch(() => ({ enabled: body.enabled }));
		return json(data);
	}

	if (Array.isArray(body.permissions)) {
		const res = await apiFetch(event, `/api/agents/${type}/permissions`, {
			method: 'PUT',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify(body.permissions),
		}).catch(() => null);
		if (!res) {
			return json({ error: "Couldn't save permissions right now. Check your connection and try again." }, { status: 503 });
		}
		if (!res.ok) {
			return json({ error: "Couldn't save permissions right now. Please try again." }, { status: 500 });
		}
		const permissions = await res.json().catch(() => []);
		return json({ permissions: Array.isArray(permissions) ? permissions : [] });
	}

	if (typeof body.rollbackVersion === 'number' && Number.isInteger(body.rollbackVersion) && body.rollbackVersion > 0) {
		const res = await apiFetch(event, `/api/agents/${type}/soul/rollback`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ version: body.rollbackVersion }),
		}).catch(() => null);
		if (!res) {
			return json({ error: "Couldn't restore that version right now. Check your connection and try again." }, { status: 503 });
		}
		if (!res.ok) {
			return json(
				{ error: res.status === 404 ? 'That version is no longer available.' : "Couldn't restore that version right now." },
				{ status: res.status === 404 ? 404 : 500 },
			);
		}
		const data = await res.json().catch(() => ({ text: '', version: body.rollbackVersion }));
		return json(data);
	}

	return json({ error: 'Check your changes and try again.' }, { status: 400 });
};

export const PUT: RequestHandler = async (event) => {
	const type = encodeURIComponent(event.params.type);
	const body = await event.request.json().catch(() => null);
	if (!body || typeof body !== 'object' || typeof (body as { text?: unknown }).text !== 'string') {
		return json({ error: 'Enter instructions for this crew and try again.' }, { status: 400 });
	}
	const response = await apiFetch(event, `/api/agents/${type}/soul`, {
		method: 'PUT',
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify({ text: (body as { text: string }).text }),
	}).catch(() => null);
	if (!response) {
		return json({ error: "Couldn't save changes right now. Check your connection and try again." }, { status: 503 });
	}
	if (!response.ok) {
		const message =
			response.status === 400
				? 'Instructions are too long. Shorten them and try again.'
				: "Couldn't save instructions right now. Please try again.";
		return json({ error: message }, { status: response.status === 400 ? 400 : 500 });
	}
	const data = await response.json().catch(() => ({ text: '', version: 1 }));
	return json(data);
};

export const DELETE: RequestHandler = async (event) => {
	const type = encodeURIComponent(event.params.type);
	const response = await apiFetch(event, `/api/agents/${type}`, {
		method: 'DELETE',
	}).catch(() => null);
	if (!response) {
		return json({ error: "Couldn't reach Nomi right now. Please try again." }, { status: 503 });
	}
	if (response.ok || response.status === 204) {
		return json({ ok: true });
	}
	if (response.status === 404) {
		return json({ error: 'This crew was already removed.' }, { status: 404 });
	}
	return json({ error: "Couldn't remove this crew right now. Please try again." }, { status: 500 });
};
