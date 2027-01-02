import { isRedirect } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import type { ContainerUsage, DatabaseTable, IssueBoard, DeployOverview, ExportSummary, ProjectShowcase, DomainAnswer, MetricsRange, ProjectDetail, ProjectDomain, ProjectList, ProjectMembers, ProjectMetrics, ProjectSecrets, QueryResult, SandboxLogs, SandboxStatus } from '$lib/adapters/api';
import { apiFetch, type ApiEvent } from './api';
import { readTable } from '$lib/projects/database';
import type { OwnDomain } from '$lib/projects/domains';
import type { AskQueue, PublishRequestRow } from '$lib/projects/asks';

// A project's workspace on the server: the project (its files and chat), where it's live (the
// list carries the address; the project itself doesn't), and finding a project by its chat.

async function call(event: ApiEvent, path: string, priority: 'high' | 'normal' = 'normal'): Promise<Response> {
	try {
		return await apiFetch(event, path, undefined, { priority });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return new Response('', { status: 503 });
	}
}

export type LoadedProject = { project: ProjectDetail; live: { url: string; deploys: number } | null; domain: string | null } | { project: null; status: number };
export type ProjectListMeta = { live: { url: string; deploys: number } | null; domain: string | null };

export async function loadProjectOnly(event: ApiEvent, id: string): Promise<{ project: ProjectDetail } | { project: null; status: number }> {
	const detail = await call(event, `/api/projects/${encodeURIComponent(id)}`, 'high');
	if (!detail.ok) return { project: null, status: detail.status };
	return { project: (await detail.json()) as ProjectDetail };
}

export async function loadProjectListMeta(event: ApiEvent, id: string): Promise<ProjectListMeta> {
	const list = await call(event, '/api/projects');
	const projects = list.ok ? ((await list.json()) as ProjectList) : null;
	const summary = projects?.projects.find((one) => one.id === id);
	return {
		live: summary?.deploy_url ? { url: summary.deploy_url, deploys: summary.deploys_count ?? 0 } : null,
		domain: projects?.base_domain ?? null,
	};
}

export async function loadProject(event: ApiEvent, id: string): Promise<LoadedProject> {
	const [detail, meta] = await Promise.all([loadProjectOnly(event, id), loadProjectListMeta(event, id)]);
	if (!detail.project) return detail;
	return { project: detail.project, ...meta };
}

/** The project a chat belongs to, or null when it's an ordinary chat. */
export async function projectOfChat(event: ApiEvent, sessionId: string): Promise<string | null> {
	const response = await call(event, `/api/projects/by-session/${encodeURIComponent(sessionId)}`);
	return response.ok ? ((await response.json()) as { id: string }).id : null;
}

/** What's published and what's waiting; null where the backend can't say. */
export async function loadDeploy(event: ApiEvent, id: string): Promise<DeployOverview | null> {
	const response = await call(event, `/api/projects/${encodeURIComponent(id)}/deploy`);
	return response.ok ? ((await response.json()) as DeployOverview) : null;
}

export type Sent = { ok: true } | { ok: false; status: number; message: string };

async function post(event: ApiEvent, path: string, body?: unknown): Promise<Sent> {
	let response: Response;
	try {
		response = await apiFetch(event, path, { method: 'POST', ...(body !== undefined && { body: JSON.stringify(body) }) });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { ok: false, status: 503, message: '' };
	}
	const said = (await response.text()).trim();
	let message = said.slice(0, 300);
	try {
		const parsed = JSON.parse(said);
		if (parsed?.error === 'check_failed') message = m.publish_not_safe();
		else if (typeof parsed?.message === 'string') message = parsed.message;
		else if (typeof parsed?.error === 'string') message = parsed.error;
	} catch {}
	return response.ok ? { ok: true } : { ok: false, status: response.status, message };
}

/** Sends the project's current files live (production); the publish runs on its own. */
export const publish = (event: ApiEvent, id: string) => post(event, `/api/projects/${encodeURIComponent(id)}/deploy/publish`, {});
/** Publishes an earlier deploy's build again, as a new deploy. */
export const rollBack = (event: ApiEvent, id: string, publishId: string) =>
	post(event, `/api/projects/${encodeURIComponent(id)}/deploy/publishes/${encodeURIComponent(publishId)}/rollback`);

/** The app's address; null where the backend can't say. */
export async function loadDomain(event: ApiEvent, id: string): Promise<ProjectDomain | null> {
	const response = await call(event, `/api/projects/${encodeURIComponent(id)}/domain`);
	return response.ok ? ((await response.json()) as ProjectDomain) : null;
}

/** Whether a name is free, as the hosting answers it (its reason and free names when it isn't). */
export async function checkDomain(event: ApiEvent, id: string, name: string): Promise<DomainAnswer | { error: string }> {
	const response = await call(event, `/api/projects/${encodeURIComponent(id)}/domain/check?subdomain=${encodeURIComponent(name)}`);
	if (response.ok) return (await response.json()) as DomainAnswer;
	return { error: (await response.text()).trim().slice(0, 300) };
}

export type DomainChange = { ok: true; url: string | null } | { ok: false; status: number; answer?: DomainAnswer; message: string };

/** Moves production to another name; a refusal comes back with why and free names. */
export async function changeDomain(event: ApiEvent, id: string, name: string): Promise<DomainChange> {
	let response: Response;
	try {
		response = await apiFetch(event, `/api/projects/${encodeURIComponent(id)}/domain`, { method: 'PUT', body: JSON.stringify({ subdomain: name }) });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { ok: false, status: 503, message: '' };
	}
	const text = await response.text();
	if (response.ok) return { ok: true, url: ((text ? JSON.parse(text) : {}) as { url?: string }).url ?? null };
	if (response.status === 409) {
		try {
			const answer = JSON.parse(text) as DomainAnswer;
			return { ok: false, status: 409, answer, message: answer.message ?? '' };
		} catch {
			return { ok: false, status: 409, message: text.trim().slice(0, 300) };
		}
	}
	return { ok: false, status: response.status, message: text.trim().slice(0, 300) };
}

export type Monitoring = { metrics: ProjectMetrics | null; usage: ContainerUsage[] | null; logs: string[] | null; note: string | null };

/** The running app's numbers, what it uses and its last lines; each null where it couldn't be had. */
export async function loadMonitor(event: ApiEvent, id: string, range: MetricsRange): Promise<Monitoring> {
	const at = `/api/projects/${encodeURIComponent(id)}/deploy`;
	const [metrics, usage, logs] = await Promise.all([call(event, `${at}/metrics?range=${range}`), call(event, `${at}/usage`), call(event, `${at}/logs?tail=40`)]);
	const logBody = logs.ok ? ((await logs.json()) as { lines: string[]; note?: string }) : null;
	return {
		metrics: metrics.ok ? ((await metrics.json()) as ProjectMetrics) : null,
		usage: usage.ok ? ((await usage.json()) as { containers: ContainerUsage[] }).containers : null,
		logs: logBody?.lines ?? null,
		note: logBody?.note ?? null,
	};
}

export type DatabaseView = { tables: DatabaseTable[]; table: DatabaseTable | null; rows: QueryResult | null } | { error: string; status: number };

/**
 * A project's tables (development or production) and the first rows of the one asked for (else the
 * first), read only: the statement is built here from a table the backend listed.
 */
export async function readDatabase(event: ApiEvent, id: string, source: 'development' | 'production', wanted: string | null, limit = 50): Promise<DatabaseView> {
	const at = `/api/projects/${encodeURIComponent(id)}/database`;
	const listed = await call(event, `${at}/tables?source=${source}`);
	if (!listed.ok) return { error: (await listed.text()).trim().slice(0, 300), status: listed.status };
	const tables = (await listed.json()) as DatabaseTable[];
	const table = tables.find((one) => `${one.schema}.${one.name}` === wanted) ?? tables[0] ?? null;
	if (!table) return { tables, table: null, rows: null };
	let response: Response;
	try {
		response = await apiFetch(event, `${at}/query`, { method: 'POST', body: JSON.stringify({ sql: readTable(table, limit), source }) });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { error: '', status: 503 };
	}
	if (!response.ok) return { error: (await response.text()).trim().slice(0, 300), status: response.status };
	return { tables, table, rows: (await response.json()) as QueryResult };
}

export type RelayView = import('$lib/adapters/api').RelayOverview | { error: string; status: number };

export async function readRelay(event: ApiEvent, id: string, source: 'development' | 'production'): Promise<RelayView> {
	const response = await call(event, `/api/projects/${encodeURIComponent(id)}/relay?source=${source}`);
	if (!response.ok) return { error: (await response.text()).trim().slice(0, 300), status: response.status };
	return (await response.json()) as import('$lib/adapters/api').RelayOverview;
}

export async function runDatabaseQuery(
	event: ApiEvent,
	id: string,
	source: 'development' | 'production',
	sql: string,
): Promise<{ ok: true; result: QueryResult } | { ok: false; status: number; message: string }> {
	let response: Response;
	try {
		response = await apiFetch(event, `/api/projects/${encodeURIComponent(id)}/database/query`, {
			method: 'POST',
			body: JSON.stringify({ sql, source }),
		});
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { ok: false, status: 503, message: '' };
	}
	if (!response.ok) return { ok: false, status: response.status, message: (await response.text()).trim().slice(0, 300) };
	return { ok: true, result: (await response.json()) as QueryResult };
}

export const retryRelaySetup = (event: ApiEvent, id: string, source: 'development' | 'production') =>
	send(event, `/api/projects/${encodeURIComponent(id)}/relay/retry?source=${source}`, 'POST');

export type AutoconfigDevDbOutcome =
	| { ok: true; connected: boolean; already_connected: boolean; url: string }
	| { ok: false; status: number; message: string };

export async function autoconfigDevDatabase(event: ApiEvent, id: string): Promise<AutoconfigDevDbOutcome> {
	let response: Response;
	try {
		response = await apiFetch(event, `/api/projects/${encodeURIComponent(id)}/relay/autoconfig`, { method: 'POST' });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { ok: false, status: 503, message: '' };
	}
	if (!response.ok) return { ok: false, status: response.status, message: (await response.text()).trim().slice(0, 300) };
	const data = (await response.json()) as { connected: boolean; already_connected: boolean; url: string };
	return { ok: true, ...data };
}

/** A workspace a project can move to (`/transfer/orgs?q=`); never the one it's in, nor a personal one. */
export type TransferTarget = { id: string; name: string; is_personal: boolean; owner_name: string | null; my_role: string | null };

export async function transferTargets(event: ApiEvent, id: string, query: string): Promise<TransferTarget[] | null> {
	const response = await call(event, `/api/projects/${encodeURIComponent(id)}/transfer/orgs${query ? `?q=${encodeURIComponent(query)}` : ''}`);
	return response.ok ? ((await response.json()) as TransferTarget[]) : null;
}

async function send(event: ApiEvent, path: string, method: string, body?: unknown): Promise<Sent> {
	let response: Response;
	try {
		response = await apiFetch(event, path, { method, ...(body !== undefined && { body: JSON.stringify(body) }) });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { ok: false, status: 503, message: '' };
	}
	return response.ok ? { ok: true } : { ok: false, status: response.status, message: (await response.text()).trim().slice(0, 300) };
}

/** Gives the project to another workspace; the person types its name to confirm. */
export const transfer = (event: ApiEvent, id: string, targetOrgId: string, confirmName: string) =>
	send(event, `/api/projects/${encodeURIComponent(id)}/transfer`, 'POST', { target_org_id: targetOrgId, confirm_name: confirmName });
/** Stops serving the live app (production); code, data and deploys stay, and publishing brings it back. */
export const takeDown = (event: ApiEvent, id: string) => send(event, `/api/projects/${encodeURIComponent(id)}/deploy/environments/production`, 'DELETE');

const at = (id: string) => `/api/projects/${encodeURIComponent(id)}`;

/** Who's in the project's workspace and their place on the project; null where it can't be read. */
export async function loadPeople(event: ApiEvent, id: string): Promise<ProjectMembers | null> {
	const response = await call(event, `${at(id)}/members`);
	return response.ok ? ((await response.json()) as ProjectMembers) : null;
}

/** Invites an address as `build` (admin), `prompt` (member) or `view` (viewer). */
/** What an invite gives back: someone already in the workspace is added at once; anyone else gets a link that runs out. */
export type InviteAnswer = { added: boolean; path: string | null; expires_at: string | null };
export async function invitePerson(event: ApiEvent, id: string, email: string, role: 'build' | 'prompt' | 'view'): Promise<({ ok: true } & InviteAnswer) | { ok: false; status: number; message: string }> {
	let response: Response;
	try {
		response = await apiFetch(event, `${at(id)}/invites`, { method: 'POST', body: JSON.stringify({ email, role }) });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { ok: false, status: 503, message: '' };
	}
	if (!response.ok) return { ok: false, status: response.status, message: (await response.text()).trim().slice(0, 300) };
	const body = (await response.json().catch(() => null)) as Partial<InviteAnswer> | null;
	return { ok: true, added: body?.added ?? false, path: body?.path ?? null, expires_at: body?.expires_at ?? null };
}
export const setPersonRole = (event: ApiEvent, id: string, userId: string, role: 'admin' | 'member' | 'viewer') => send(event, `${at(id)}/members/${encodeURIComponent(userId)}`, 'PUT', { role });
export const removePerson = (event: ApiEvent, id: string, userId: string) => send(event, `${at(id)}/members/${encodeURIComponent(userId)}`, 'DELETE');
/** Opens the project to the whole workspace, or only to the people added. */
export const setAccess = (event: ApiEvent, id: string, access: 'org' | 'members') => send(event, `${at(id)}/access`, 'PUT', { access });

/** The project's environment variables, names only. */
export async function loadSecrets(event: ApiEvent, id: string): Promise<ProjectSecrets | null> {
	const response = await call(event, `${at(id)}/secrets`);
	return response.ok ? ((await response.json()) as ProjectSecrets) : null;
}
export const setSecret = (event: ApiEvent, id: string, name: string, value: string) => send(event, `${at(id)}/secrets/${encodeURIComponent(name)}`, 'PUT', { value });
export const removeSecret = (event: ApiEvent, id: string, name: string) => send(event, `${at(id)}/secrets/${encodeURIComponent(name)}`, 'DELETE');

/** What an export holds; null where it can't be read. */
export async function exportSummary(event: ApiEvent, id: string): Promise<ExportSummary | null> {
	const response = await call(event, `${at(id)}/export`);
	return response.ok ? ((await response.json()) as ExportSummary) : null;
}

/** One commit of the project's files to `owner/name` on GitHub, with the person's GitHub. */
export const pushToGithub = (event: ApiEvent, id: string, push: { repo: string; create: boolean; private: boolean }) => send(event, `${at(id)}/export/github`, 'POST', push);

/** Whether the live app is on show; null where it can't be read. */
export async function loadShowcase(event: ApiEvent, id: string): Promise<ProjectShowcase | null> {
	const response = await call(event, `${at(id)}/showcase`);
	return response.ok ? ((await response.json()) as ProjectShowcase) : null;
}
export const setShowcase = (event: ApiEvent, id: string, showcase: boolean, blurb: string | null) => send(event, `${at(id)}/showcase`, 'PUT', { showcase, blurb });

export type ProjectFile = { path: string; content: string; binary: false } | { path: string; binary: true } | { error: string; status: number };

/** One of the project's files as text; an image, a font or anything not UTF-8 is said to be binary. */
export async function projectFile(event: ApiEvent, id: string, path: string): Promise<ProjectFile> {
	const response = await call(event, `${at(id)}/files/${path.split('/').map(encodeURIComponent).join('/')}`);
	if (!response.ok) return { error: (await response.text()).trim().slice(0, 200), status: response.status };
	const bytes = new Uint8Array(await response.arrayBuffer());
	try {
		return { path, content: new TextDecoder('utf-8', { fatal: true }).decode(bytes), binary: false };
	} catch {
		return { path, binary: true };
	}
}

export type SandboxLoadResult = { status: SandboxStatus | null; transient: boolean };

/** The project's sandbox and whether a failed read was transient (5xx, a timeout, or asked too often). */
export async function loadSandboxResult(event: ApiEvent, id: string): Promise<SandboxLoadResult> {
	const response = await call(event, `${at(id)}/sandbox`);
	if (response.ok) return { status: (await response.json()) as SandboxStatus, transient: false };
	return { status: null, transient: response.status >= 500 || response.status === 408 || response.status === 429 };
}

/** The project's sandbox: where it runs, whether the sandbox may be used, its phase; null where it can't be read. */
export async function loadSandbox(event: ApiEvent, id: string): Promise<SandboxStatus | null> {
	return (await loadSandboxResult(event, id)).status;
}

/** The sandbox's dev server output from `offset` on; null where it can't be read. */
export async function sandboxLogs(event: ApiEvent, id: string, offset: number): Promise<SandboxLogs | null> {
	const response = await call(event, `${at(id)}/sandbox/logs?offset=${offset}`);
	return response.ok ? ((await response.json()) as SandboxLogs) : null;
}

/**
 * The page's heartbeat, which keeps the sandbox awake while the workspace is open. `runtime=sandbox`
 * tells the backend this is the sandbox page, so it leaves Koda's commands to the sandbox.
 */
export async function sandboxBeat(event: ApiEvent, id: string): Promise<boolean> {
	return (await call(event, `${at(id)}/runtime?runtime=sandbox`)).ok;
}

export const startSandbox = (event: ApiEvent, id: string, retry = false) => post(event, `${at(id)}/sandbox/start${retry ? '?retry=true' : ''}`);
export const stopSandbox = (event: ApiEvent, id: string) => post(event, `${at(id)}/sandbox/stop`);

/** Whether the project keeps any tables (its development database); false where that can't be read. */
export async function hasTables(event: ApiEvent, id: string): Promise<boolean> {
	const response = await call(event, `${at(id)}/database/tables?source=development`);
	return response.ok && ((await response.json()) as DatabaseTable[]).length > 0;
}

/** The project's chat: the queue lives on the chat, so the project is read for it (and the chat is this project's). */
async function chatOf(event: ApiEvent, id: string): Promise<string | null> {
	const response = await call(event, at(id));
	return response.ok ? (((await response.json()) as { session_id?: string }).session_id ?? null) : null;
}

/** The asks waiting or running in the project's chat, in the order they'll be answered; null where it can't be read. */
export async function loadQueue(event: ApiEvent, id: string): Promise<AskQueue | null> {
	const session = await chatOf(event, id);
	if (!session) return null;
	const response = await call(event, `/api/sessions/${encodeURIComponent(session)}/queue`);
	return response.ok ? ((await response.json()) as AskQueue) : null;
}

/** Answers this waiting ask next; the line as it is now, or why not. */
export async function moveFirst(event: ApiEvent, id: string, jobId: string): Promise<({ ok: true } & AskQueue) | Exclude<Sent, { ok: true }>> {
	const session = await chatOf(event, id);
	if (!session) return { ok: false, status: 404, message: '' };
	let response: Response;
	try {
		response = await apiFetch(event, `/api/sessions/${encodeURIComponent(session)}/queue/${encodeURIComponent(jobId)}/first`, { method: 'POST' });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { ok: false, status: 503, message: '' };
	}
	if (!response.ok) return { ok: false, status: response.status, message: (await response.text()).trim().slice(0, 300) };
	return { ok: true, ...((await response.json()) as AskQueue) };
}

/** Removes a waiting ask from the line; the line as it is now, or why not. */
export async function removeQueuedAsk(event: ApiEvent, id: string, jobId: string): Promise<({ ok: true } & AskQueue) | Exclude<Sent, { ok: true }>> {
	const session = await chatOf(event, id);
	if (!session) return { ok: false, status: 404, message: '' };
	let response: Response;
	try {
		response = await apiFetch(event, `/api/sessions/${encodeURIComponent(session)}/queue/${encodeURIComponent(jobId)}`, { method: 'DELETE' });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { ok: false, status: 503, message: '' };
	}
	if (!response.ok) return { ok: false, status: response.status, message: (await response.text()).trim().slice(0, 300) };
	return { ok: true, ...((await response.json()) as AskQueue) };
}

/** The project's requests to publish, open ones first; null where they can't be read. */
export async function loadRequests(event: ApiEvent, id: string): Promise<{ requests: PublishRequestRow[] } | null> {
	const response = await call(event, `${at(id)}/deploy/requests`);
	return response.ok ? ((await response.json()) as { requests: PublishRequestRow[] }) : null;
}

/** Asks the project's admins to publish (someone who may change it but not publish it). */
export const askToPublish = (event: ApiEvent, id: string) => send(event, `${at(id)}/deploy/requests`, 'POST', {});
/** An admin publishes (approve) or declines a request; the person who asked takes it back (cancel). */
export const answerRequest = (event: ApiEvent, id: string, requestId: string, action: 'approve' | 'decline' | 'cancel') =>
	send(event, `${at(id)}/deploy/requests/${encodeURIComponent(requestId)}`, 'POST', { action });

/** Someone else with the project open: what they look at (preview, code or terminal) and which file. */
export type PresentPerson = { user_id: string; name: string; avatar_url: string | null; view: string | null; path: string | null };
/** Who else has the project open, longest-present first, and who's asking; null where it can't be read. */
export async function loadPresence(event: ApiEvent, id: string): Promise<{ me: string; people: PresentPerson[] } | null> {
	const response = await call(event, `${at(id)}/presence`);
	return response.ok ? ((await response.json()) as { me: string; people: PresentPerson[] }) : null;
}

/** The project's own domains (the primary first); null where they can't be read. */
export async function loadOwnDomains(event: ApiEvent, id: string): Promise<OwnDomain[] | null> {
	const response = await call(event, `${at(id)}/domains`);
	return response.ok ? ((await response.json()) as OwnDomain[]) : null;
}
const domainPath = (id: string, hostname: string) => `${at(id)}/domains/${encodeURIComponent(hostname)}`;
/** A domain the person owns, looked up once as it's added (the app must be live). */
export const addOwnDomain = (event: ApiEvent, id: string, hostname: string) => send(event, `${at(id)}/domains`, 'POST', { hostname });
/** Check now: its records looked up again. */
export const checkOwnDomain = (event: ApiEvent, id: string, hostname: string) => send(event, `${domainPath(id, hostname)}/check`, 'POST');
/** The address the app answers at first (only once every record is found). */
export const makeDomainPrimary = (event: ApiEvent, id: string, hostname: string) => send(event, `${domainPath(id, hostname)}/primary`, 'PUT');
export const removeOwnDomain = (event: ApiEvent, id: string, hostname: string) => send(event, domainPath(id, hostname), 'DELETE');

/**
 * A row's new values, found by its primary key (the backend checks the table, the columns and the
 * key against the catalog, and casts each value to its column's type); the database's own reason
 * when it refuses.
 */
export async function editRow(
	event: ApiEvent,
	id: string,
	source: 'development' | 'production',
	table: { schema: string; name: string },
	key: Record<string, unknown>,
	changes: Record<string, unknown>,
): Promise<{ ok: true; row: Record<string, unknown> } | { ok: false; status: number; message: string }> {
	const path = `${at(id)}/database/tables/${encodeURIComponent(table.schema)}/${encodeURIComponent(table.name)}/rows`;
	let response: Response;
	try {
		response = await apiFetch(event, path, { method: 'PATCH', body: JSON.stringify({ key, changes, source }) });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { ok: false, status: 503, message: '' };
	}
	if (!response.ok) return { ok: false, status: response.status, message: (await response.text()).trim().slice(0, 300) };
	return { ok: true, row: ((await response.json()) as { row: Record<string, unknown> }).row };
}

/** A dump of the database (a `.sql` file), as the backend streams it. */
export const databaseDump = (event: ApiEvent, id: string, source: 'development' | 'production') => call(event, `${at(id)}/database/dump?source=${source}`);

/** The project's issues as its board (the Issues sheet); null where it can't be read. */
export async function loadBoard(event: ApiEvent, id: string): Promise<IssueBoard | null> {
	const response = await call(event, `${at(id)}/board`);
	return response.ok ? ((await response.json()) as IssueBoard) : null;
}

/** Moves an issue to a column at a place in it; into Ready to dev hands it to the crew. */
export const moveIssue = (event: ApiEvent, id: string, number: number, columnId: string, index: number) =>
	send(event, `${at(id)}/issues/${number}/move`, 'POST', { column_id: columnId, index });

/** Hands an issue the crew couldn't finish back to them. */
export const retryIssue = (event: ApiEvent, id: string, number: number) => send(event, `${at(id)}/issues/${number}/retry`, 'POST');

const encodeFilePath = (path: string) => path.split('/').map(encodeURIComponent).join('/');

/** Creates or updates a project file (text or base64 binary). */
export const saveProjectFile = (event: ApiEvent, id: string, path: string, content: string, encoding?: 'base64') =>
	send(event, `${at(id)}/files/${encodeFilePath(path)}`, 'PUT', encoding ? { content, encoding } : { content });

/** Deletes a file from the project. */
export const deleteProjectFile = (event: ApiEvent, id: string, path: string) =>
	send(event, `${at(id)}/files/${encodeFilePath(path)}`, 'DELETE');

export type ImportOutcome = { ok: true; imported: number; skipped: number; stack: string } | { ok: false; status: number; message: string };

async function sendImport(event: ApiEvent, path: string, init: RequestInit): Promise<ImportOutcome> {
	let response: Response;
	try {
		response = await apiFetch(event, path, init);
	} catch (error) {
		if (isRedirect(error)) throw error;
		return { ok: false, status: 503, message: '' };
	}
	if (!response.ok) return { ok: false, status: response.status, message: (await response.text()).trim().slice(0, 300) };
	const data = (await response.json()) as { imported: number; skipped: number; stack: string };
	return { ok: true, ...data };
}

/** Imports a batch of uploaded files into the project. */
export const importProjectFiles = (event: ApiEvent, id: string, files: { path: string; content: string; encoding?: 'base64' }[], finish = true) =>
	sendImport(event, `${at(id)}/import/files`, { method: 'POST', body: JSON.stringify({ files, finish }) });

/** Imports a raw .zip archive into the project. */
export const importProjectArchive = (event: ApiEvent, id: string, body: ArrayBuffer) =>
	sendImport(event, `${at(id)}/import`, { method: 'POST', headers: { 'content-type': 'application/zip' }, body });

/** Imports a GitHub repository into the project. */
export const importProjectGithub = (event: ApiEvent, id: string, repo: string, ref?: string) =>
	sendImport(event, `${at(id)}/import/github`, { method: 'POST', body: JSON.stringify({ repo, ...(ref ? { ref } : {}) }) });

/** Imports a file, zip archive, or GitHub repository from a link. */
export const importProjectUrl = (event: ApiEvent, id: string, url: string, path?: string) =>
	sendImport(event, `${at(id)}/import/url`, { method: 'POST', body: JSON.stringify({ url, ...(path ? { path } : {}) }) });

/** Saves a project's SEO & OpenGraph metadata. */
export async function saveProjectSeo(
	event: ApiEvent,
	id: string,
	seo: import('$lib/adapters/api').ProjectSeoInput,
): Promise<{ ok: true; seo: import('$lib/adapters/api').ProjectSeo } | { ok: false; status: number; message: string }> {
	const response = await apiFetch(event, `${at(id)}/seo`, { method: 'PUT', body: JSON.stringify(seo) });
	if (!response.ok) return { ok: false, status: response.status, message: (await response.text()).trim().slice(0, 200) };
	return { ok: true, seo: (await response.json()) as import('$lib/adapters/api').ProjectSeo };
}

export async function loadProjectBranding(
	event: ApiEvent,
	id: string,
): Promise<{ ok: true; data: import('$lib/adapters/api').ProjectBrandingResponse } | { ok: false; status: number; message: string }> {
	const response = await call(event, `${at(id)}/branding`);
	if (!response.ok) return { ok: false, status: response.status, message: (await response.text()).trim().slice(0, 200) };
	return { ok: true, data: (await response.json()) as import('$lib/adapters/api').ProjectBrandingResponse };
}

export async function saveProjectBranding(
	event: ApiEvent,
	id: string,
	input: import('$lib/adapters/api').ProjectSeoInput,
): Promise<{ ok: true; data: import('$lib/adapters/api').ProjectBrandingResponse } | { ok: false; status: number; message: string }> {
	const response = await apiFetch(event, `${at(id)}/branding`, { method: 'PUT', body: JSON.stringify(input) });
	if (!response.ok) return { ok: false, status: response.status, message: (await response.text()).trim().slice(0, 200) };
	return { ok: true, data: (await response.json()) as import('$lib/adapters/api').ProjectBrandingResponse };
}

