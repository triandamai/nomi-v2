import type { Connection } from '$lib/admin/api';
import { EMBEDDING_CONNECTION_KINDS } from '$lib/admin/models';
import { getJson } from '$lib/server/admin';
import type { LayoutServerLoad } from './$types';

/**
 * The connected providers embedding can run on (Models → Providers), so their key isn't typed
 * again. When they can't be read the page still offers its own key.
 */
export const load: LayoutServerLoad = async (event) => {
	const listed = await getJson<{ connections: Connection[] }>(event, '/api/admin/settings/llm/connections');
	const usable = listed.ok ? listed.data.connections.filter((connection) => (EMBEDDING_CONNECTION_KINDS as readonly string[]).includes(connection.kind)) : [];
	return { connections: usable.map((connection) => ({ id: connection.id, label: connection.label })) };
};
