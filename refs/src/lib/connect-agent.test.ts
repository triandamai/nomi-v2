import { describe, expect, it } from 'vitest';
import { waysToConnect } from './connect-agent';

const ways = Object.fromEntries(waysToConnect('https://refs.nomi.build/api/mcp', 'refs_abc').map(({ value, code }) => [value, code]));

describe('waysToConnect', () => {
	it('gives Claude Code one command', () => {
		expect(ways.claude).toBe('claude mcp add --transport http --scope user sora-refs https://refs.nomi.build/api/mcp --header "Authorization: Bearer refs_abc"');
	});

	it('gives Cursor and others valid JSON', () => {
		expect(JSON.parse(ways.cursor)).toEqual({ mcpServers: { 'sora-refs': { url: 'https://refs.nomi.build/api/mcp', headers: { Authorization: 'Bearer refs_abc' } } } });
	});

	it('gives Codex its settings', () => {
		expect(ways.codex).toBe('[mcp_servers.sora-refs]\nurl = "https://refs.nomi.build/api/mcp"\nhttp_headers = { "Authorization" = "Bearer refs_abc" }');
	});
});
