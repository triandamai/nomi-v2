import { m } from '$lib/paraglide/messages';

export type CatalogApp = {
	id: string;
	name: string;
	category: string;
	for_agent: string;
	access: string[];
	available: boolean;
};

export type McpServer = {
	id: string;
	name: string;
	url: string;
	created_at: string;
	auth_kind: string;
	connected: boolean;
	status: string;
	last_used_at: string | null;
};

export type RecommendedMcpServer = {
	name: string;
	url: string;
	description: string;
	auth: string;
	built_in: boolean;
};

export type McpServersPayload = {
	servers: McpServer[];
	recommended: RecommendedMcpServer[];
	callable: boolean;
};

export type McpStatusKind = 'built_in' | 'connected' | 'expired' | 'not_connected';

export type McpPresetItem = {
	key: string;
	name: string;
	label: string;
	url: string;
	description: string;
	auth: 'none' | 'oauth';
	builtIn: boolean;
	status: McpStatusKind;
	server: McpServer | null;
};

export type McpCustomItem = {
	server: McpServer;
	status: McpStatusKind;
};

export const BUILTIN_INTERNET_AESTHETICS: RecommendedMcpServer = {
	name: 'internet-aesthetics',
	url: 'https://internetaesthetics.com/mcp',
	description: '168 named internet visual styles, palettes, markers, and live moodboard references for Sora.',
	auth: 'none',
	built_in: true,
};

export const DEFAULT_RECOMMENDED_DESIGN_MCP: RecommendedMcpServer[] = [
	BUILTIN_INTERNET_AESTHETICS,
	{
		name: 'getdesign',
		url: 'https://getdesign.md/api/mcp',
		description: 'Live DESIGN.md design-system search from getdesign.md (sign in once; 129 core systems are already built in).',
		auth: 'oauth',
		built_in: false,
	},
	{
		name: 'figma',
		url: 'https://mcp.figma.com/mcp',
		description: 'Read Figma frames, variables, and design tokens.',
		auth: 'oauth',
		built_in: false,
	},
];

const DISPLAY_LABELS: Record<string, string> = {
	'internet-aesthetics': 'Internet Aesthetics',
	getdesign: 'getdesign.md',
	figma: 'Figma',
};

const MCP_ERROR_COPY: Record<string, () => string> = {
	private_url: m.mcp_error_private_url,
	invalid_url: m.mcp_error_invalid_url,
	missing_url: m.mcp_error_missing_url,
	missing_name: m.mcp_error_missing_name,
	dcr_not_supported: m.mcp_error_dcr_not_supported,
	oauth_rejected: m.mcp_error_oauth_rejected,
	oauth_unavailable: m.mcp_error_oauth_unavailable,
	too_many: m.mcp_error_too_many,
	state_expired: m.mcp_error_state_expired,
	invalid_callback: m.mcp_error_invalid_callback,
	already_added: m.mcp_error_already_added,
	command_not_supported: m.mcp_error_command_not_supported,
	invalid_origin: m.mcp_error_invalid_origin,
	missing_origin: m.mcp_error_invalid_origin,
	not_found: m.mcp_error_not_found,
};

export function displayMcpLabel(name: string): string {
	const key = name.trim().toLowerCase();
	return DISPLAY_LABELS[key] ?? name.trim();
}

export function normalizeMcpUrl(raw: string): string {
	const trimmed = raw.trim();
	try {
		const parsed = new URL(trimmed);
		const pathname = parsed.pathname.length > 1 ? parsed.pathname.replace(/\/+$/, '') : parsed.pathname;
		return `${parsed.protocol.toLowerCase()}//${parsed.host.toLowerCase()}${pathname}${parsed.search}`;
	} catch {
		return trimmed;
	}
}

export function resolveServerStatus(server: McpServer): McpStatusKind {
	if (server.status === 'expired') return 'expired';
	if (server.connected || server.status === 'ok' || server.auth_kind === 'none') return 'connected';
	return 'expired';
}

function ensureBuiltIn(recommended: RecommendedMcpServer[]): RecommendedMcpServer[] {
	const source = recommended.length ? recommended : DEFAULT_RECOMMENDED_DESIGN_MCP;
	const hasBuiltIn = source.some((item) => normalizeMcpUrl(item.url) === normalizeMcpUrl(BUILTIN_INTERNET_AESTHETICS.url));
	return hasBuiltIn ? source : [BUILTIN_INTERNET_AESTHETICS, ...source];
}

export function mergeDesignMcpPresets(
	recommended: RecommendedMcpServer[],
	servers: McpServer[],
): { presets: McpPresetItem[]; customServers: McpCustomItem[] } {
	const serverByUrl = new Map<string, McpServer>();
	for (const server of servers) {
		serverByUrl.set(normalizeMcpUrl(server.url), server);
	}

	const matchedIds = new Set<string>();
	const presets: McpPresetItem[] = ensureBuiltIn(recommended).map((item) => {
		const norm = normalizeMcpUrl(item.url);
		const matched = serverByUrl.get(norm) ?? null;
		if (matched) matchedIds.add(matched.id);

		const status: McpStatusKind = item.built_in
			? 'built_in'
			: matched
				? resolveServerStatus(matched)
				: 'not_connected';

		return {
			key: item.name,
			name: item.name,
			label: displayMcpLabel(item.name),
			url: item.url,
			description: item.description,
			auth: item.auth === 'oauth' ? 'oauth' : 'none',
			builtIn: item.built_in,
			status,
			server: matched,
		};
	});

	const customServers: McpCustomItem[] = servers
		.filter((server) => !matchedIds.has(server.id))
		.map((server) => ({ server, status: resolveServerStatus(server) }));

	return { presets, customServers };
}

function isRawSlug(value: string): boolean {
	return /^[a-z0-9_]+$/.test(value) || /\b(400|401|403|404|409|422|500|502|503)\b/.test(value);
}

export function mcpErrorMessage(code?: string, fallbackMessage?: string): string {
	if (code && MCP_ERROR_COPY[code]) return MCP_ERROR_COPY[code]();
	const trimmed = fallbackMessage?.trim() ?? '';
	if (trimmed && !isRawSlug(trimmed) && !MCP_ERROR_COPY[trimmed]) return trimmed;
	return m.mcp_error_other();
}
