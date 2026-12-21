import { describe, expect, it } from 'vitest';
import {
	BUILTIN_INTERNET_AESTHETICS,
	DEFAULT_RECOMMENDED_DESIGN_MCP,
	getMcpStatusMeta,
	mcpErrorMessage,
	mergeDesignMcpPresets,
	normalizeMcpUrl,
	resolveServerStatus,
	type McpServer,
} from './mcpConnections';

const makeServer = (overrides: Partial<McpServer> = {}): McpServer => ({
	id: '11111111-1111-1111-1111-111111111111',
	name: 'figma',
	url: 'https://mcp.figma.com/mcp',
	created_at: '2026-12-01T00:00:00Z',
	auth_kind: 'oauth',
	connected: true,
	status: 'ok',
	last_used_at: null,
	...overrides,
});

describe('mcpConnections', () => {
	it('exposes the built-in internet-aesthetics descriptor', () => {
		expect(BUILTIN_INTERNET_AESTHETICS).toMatchObject({
			name: 'internet-aesthetics',
			url: 'https://internetaesthetics.com/mcp',
			auth: 'none',
			built_in: true,
		});
		expect(DEFAULT_RECOMMENDED_DESIGN_MCP.map((p) => p.name)).toEqual(['internet-aesthetics', 'getdesign', 'figma']);
	});

	it('normalizes URLs for reliable preset matching', () => {
		expect(normalizeMcpUrl(' HTTPS://MCP.FIGMA.COM/mcp/ ')).toBe('https://mcp.figma.com/mcp');
		expect(normalizeMcpUrl('https://getdesign.md/api/mcp')).toBe('https://getdesign.md/api/mcp');
		expect(normalizeMcpUrl('not a url')).toBe('not a url');
	});

	it('merges recommended presets with connected, expired, and custom servers', () => {
		const figmaServer = makeServer({
			id: 'fig-1',
			name: 'figma',
			url: 'https://mcp.figma.com/mcp/',
			status: 'ok',
			connected: true,
		});
		const getdesignServer = makeServer({
			id: 'gd-1',
			name: 'getdesign',
			url: 'https://getdesign.md/api/mcp',
			status: 'expired',
			connected: false,
		});
		const customServer = makeServer({
			id: 'cust-1',
			name: 'Studio Tokens',
			url: 'https://tokens.example.com/mcp',
			auth_kind: 'none',
			status: 'none',
			connected: true,
		});

		const merged = mergeDesignMcpPresets(DEFAULT_RECOMMENDED_DESIGN_MCP, [figmaServer, getdesignServer, customServer]);

		expect(merged.presets.map((p) => [p.name, p.label, p.status, p.server?.id ?? null])).toEqual([
			['internet-aesthetics', 'Internet Aesthetics', 'built_in', null],
			['getdesign', 'getdesign.md', 'expired', 'gd-1'],
			['figma', 'Figma', 'connected', 'fig-1'],
		]);
		expect(merged.customServers).toEqual([{ server: customServer, status: 'connected' }]);
	});

	it('prepends built-in internet-aesthetics when recommended list omits it', () => {
		const merged = mergeDesignMcpPresets(
			[{ name: 'figma', url: 'https://mcp.figma.com/mcp', description: 'Figma', auth: 'oauth', built_in: false }],
			[],
		);
		expect(merged.presets.map((p) => p.name)).toEqual(['internet-aesthetics', 'figma']);
		expect(merged.presets[0].status).toBe('built_in');
		expect(merged.presets[1].status).toBe('not_connected');
	});

	it('resolves server status and badge metadata cleanly', () => {
		expect(resolveServerStatus(makeServer({ status: 'ok', connected: true }))).toBe('connected');
		expect(resolveServerStatus(makeServer({ status: 'expired', connected: false }))).toBe('expired');
		expect(resolveServerStatus(makeServer({ auth_kind: 'none', status: 'none', connected: true }))).toBe('connected');
		expect(resolveServerStatus(makeServer({ auth_kind: 'oauth', status: 'none', connected: false }))).toBe('expired');

		expect(getMcpStatusMeta('built_in')).toMatchObject({ label: 'Built-in · Ready', tone: 'accent', dot: true });
		expect(getMcpStatusMeta('connected')).toMatchObject({ label: 'Connected', tone: 'accent', dot: true });
		expect(getMcpStatusMeta('expired')).toMatchObject({ label: 'Needs reconnect', tone: 'warn', dot: true });
		expect(getMcpStatusMeta('not_connected')).toMatchObject({ label: 'Not connected', tone: 'neutral', dot: false });
	});

	it('maps every backend error code to plain human copy without raw codes or status numbers', () => {
		const codes = [
			'private_url',
			'invalid_url',
			'missing_url',
			'dcr_not_supported',
			'oauth_rejected',
			'oauth_unavailable',
			'too_many',
			'missing_name',
			'state_expired',
			'invalid_callback',
			'already_added',
			'command_not_supported',
			'invalid_origin',
			'missing_origin',
			'not_found',
		];

		for (const code of codes) {
			const msg = mcpErrorMessage(code);
			expect(msg.length).toBeGreaterThan(10);
			expect(msg).not.toContain(code);
			expect(msg).not.toMatch(/\b(400|401|403|404|409|422|500|502|503)\b/);
		}

		expect(mcpErrorMessage(undefined, 'dcr_not_supported')).not.toContain('dcr_not_supported');
		expect(mcpErrorMessage('unknown_future_slug')).toBe('Couldn’t finish that change. Please try again.');
	});
});
