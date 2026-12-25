const NAME = 'sora-refs';

export type WayToConnect = { value: string; label: string; where: string; code: string };

export function waysToConnect(address: string, key: string): WayToConnect[] {
	const bearer = `Bearer ${key}`;
	return [
		{ value: 'claude', label: 'Claude Code', where: 'Run this in a terminal.', code: `claude mcp add --transport http --scope user ${NAME} ${address} --header "Authorization: ${bearer}"` },
		{ value: 'codex', label: 'Codex', where: 'Add this to ~/.codex/config.toml.', code: `[mcp_servers.${NAME}]\nurl = "${address}"\nhttp_headers = { "Authorization" = "${bearer}" }` },
		{
			value: 'cursor',
			label: 'Cursor and others',
			where: 'Add this to ~/.cursor/mcp.json, or to the MCP settings of another agent.',
			code: JSON.stringify({ mcpServers: { [NAME]: { url: address, headers: { Authorization: bearer } } } }, null, 2),
		},
	];
}
