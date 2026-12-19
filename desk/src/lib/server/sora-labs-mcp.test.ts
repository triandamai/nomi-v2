import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { AgentCaller } from './agent-tasks';
import type { SoraReferenceDetail, SoraSearchResponse } from '$lib/domain/sora-labs';

const mockSearchSoraMoodboard = vi.fn<(...args: unknown[]) => Promise<SoraSearchResponse>>();
const mockGetSoraReferenceDetail = vi.fn<(...args: unknown[]) => Promise<SoraReferenceDetail | null>>();

vi.mock('./sora-labs-repo', () => ({
	searchSoraMoodboard: (...args: unknown[]) => mockSearchSoraMoodboard(...args),
	getSoraReferenceDetail: (...args: unknown[]) => mockGetSoraReferenceDetail(...args),
}));

import { handleMcpMessage, TOOLS } from './mcp';

const caller: AgentCaller = {
	user: {
		id: 1,
		email: 'mario@nomi.build',
		name: 'Mario',
		role: 'admin',
		memberId: 1,
		mustReset: false,
		isFounder: true,
		canEditWiki: true,
	},
	agentName: 'Sora Test Agent',
	origin: 'https://portal.nomi.build',
};

describe('Sora Labs MCP tools', () => {
	beforeEach(() => {
		mockSearchSoraMoodboard.mockReset();
		mockGetSoraReferenceDetail.mockReset();
	});

	it('registers sora_search_moodboard and sora_get_reference_extract as read-only tools', () => {
		const searchTool = TOOLS.find((t) => t.name === 'sora_search_moodboard');
		const extractTool = TOOLS.find((t) => t.name === 'sora_get_reference_extract');

		expect(searchTool).toBeDefined();
		expect(searchTool?.annotations?.readOnlyHint).toBe(true);
		expect(extractTool).toBeDefined();
		expect(extractTool?.annotations?.readOnlyHint).toBe(true);
	});

	it('dispatches sora_search_moodboard to searchSoraMoodboard and returns structuredContent', async () => {
		const sampleResult = {
			slug: 'playcanvas',
			brand_name: 'PlayCanvas',
			title: 'PlayCanvas',
			source_url: 'https://playcanvas.com',
			mode: 'dark',
			vertical: 'devtools',
			style_primary: 'gpu-terminal',
			display_font: 'Neue Haas Grotesk',
			body_font: 'Inter',
			mono_font: 'Berkeley Mono',
			palette_5: ['#090b10', '#111827', '#1f2937', '#f3f4f6', '#3b82f6'],
			why_it_matches: 'Dark mode · GPU/dev tokens · PlayCanvas · Neue Haas Grotesk',
			match_tier: 'strong' as const,
			score: 0.91,
			glicko_mu: 1640,
			is_golden: true,
			similar_slugs: ['linear-app'],
			hero_image_url: '/api/sora-labs/media/playcanvas?v=11111111',
			schema_version: 2,
			llm_enriched: true,
		};
		mockSearchSoraMoodboard.mockResolvedValue({
			query: 'obsidian gpu devtools',
			total_indexed: 402,
			matched_count: 1,
			results: [sampleResult],
			discovery: null,
			groups: { strong: [sampleResult], good: [], related: [], discovery: [] },
		});

		const res = await handleMcpMessage(
			{
				jsonrpc: '2.0',
				id: 10,
				method: 'tools/call',
				params: {
					name: 'sora_search_moodboard',
					arguments: {
						prompt: 'obsidian gpu devtools',
						mode: 'dark',
						vertical: 'devtools',
						target_color: '#3b82f6',
						similar_to: 'linear-app',
						limit: 6,
					},
				},
			},
			caller,
		);

		expect(mockSearchSoraMoodboard).toHaveBeenCalledWith({
			prompt: 'obsidian gpu devtools',
			mode: 'dark',
			vertical: 'devtools',
			targetColor: '#3b82f6',
			similarTo: 'linear-app',
			limit: 6,
		});
		const payload = res?.result as { structuredContent: SoraSearchResponse };
		expect(payload.structuredContent.results[0].brand_name).toBe('PlayCanvas');
		expect(payload.structuredContent.groups.strong).toHaveLength(1);
	});

	it('dispatches sora_get_reference_extract with selective modules and handles missing/invalid slugs', async () => {
		mockGetSoraReferenceDetail.mockResolvedValue({
			slug: 'playcanvas',
			metadata: {
				brand_name: 'PlayCanvas',
				title: 'PlayCanvas',
				source_url: 'https://playcanvas.com',
				mode: 'dark',
				vertical: 'devtools',
			},
			brand_system: {
				schema_version: 2,
				colours: { baseline: { ground: '#090b10' } },
				typography: { display: 'Neue Haas Grotesk' },
			},
			normalized_brand_system: {},
			taste_card: '',
			images: ['/api/sora-labs/media/playcanvas?v=11111111'],
			hero_image_url: '/api/sora-labs/media/playcanvas?v=11111111',
			is_golden: true,
			updated_at: '2026-12-19T00:00:00.000Z',
		});

		const okRes = await handleMcpMessage(
			{
				jsonrpc: '2.0',
				id: 11,
				method: 'tools/call',
				params: {
					name: 'sora_get_reference_extract',
					arguments: { slug: 'playcanvas', modules: ['colours', 'typography'] },
				},
			},
			caller,
		);

		expect(mockGetSoraReferenceDetail).toHaveBeenCalledWith('playcanvas', { modules: ['colours', 'typography'] });
		const okPayload = okRes?.result as { structuredContent: Record<string, unknown> };
		expect(okPayload.structuredContent.slug).toBe('playcanvas');
		expect(okPayload.structuredContent.source_url).toBe('https://playcanvas.com');
		expect(okPayload.structuredContent.hero_image_url).toBe('/api/sora-labs/media/playcanvas?v=11111111');
		expect((okPayload.structuredContent.brand_system as Record<string, unknown>).colours).toBeDefined();

		const badRes = await handleMcpMessage(
			{
				jsonrpc: '2.0',
				id: 12,
				method: 'tools/call',
				params: {
					name: 'sora_get_reference_extract',
					arguments: { slug: '../etc/passwd' },
				},
			},
			caller,
		);
		expect((badRes?.result as { isError?: boolean }).isError).toBe(true);

		mockGetSoraReferenceDetail.mockResolvedValueOnce(null);
		const missingRes = await handleMcpMessage(
			{
				jsonrpc: '2.0',
				id: 13,
				method: 'tools/call',
				params: {
					name: 'sora_get_reference_extract',
					arguments: { slug: 'does-not-exist' },
				},
			},
			caller,
		);
		expect((missingRes?.result as { isError?: boolean }).isError).toBe(true);
	});
});
