import { describe, expect, it } from 'vitest';
import type { ContainerUsage, MetricsBucket, ProjectMetrics } from '$lib/adapters/api';
import { monitorStats, resourceRows, siteStats, sourceRows, trafficBars } from './monitor';

const counters = (extra: Partial<MetricsBucket> = {}) => ({ visitors: null, requests: null, errors_5xx: null, errors_4xx: null, p50_ms: null, p95_ms: null, ...extra });
const metrics = (extra: Partial<ProjectMetrics> = {}): ProjectMetrics => ({ range: '24h', step: '1h', buckets: [], totals: counters(), previous_totals: counters(), ...extra });

describe('the Monitor’s numbers', () => {
	it('says requests, errors with their share, p95 and visitors', () => {
		expect(monitorStats(metrics({ totals: counters({ requests: 214, errors_5xx: 3, p95_ms: 182.4, visitors: 37 }) }))).toEqual({ requests: '214', errors: '3', errorShare: '1.4%', p95: '182 ms', visitors: '37' });
	});

	it('leaves what wasn’t measured unsaid, never 0', () => {
		expect(monitorStats(metrics())).toEqual({ requests: null, errors: null, errorShare: null, p95: null, visitors: null });
		expect(monitorStats(metrics({ totals: counters({ requests: 0, errors_5xx: 0 }) })).errorShare).toBeNull();
	});
});

describe('a site’s numbers', () => {
	it('says form sends with their share of visits, uptime and how long it’s been looked at', () => {
		const site = metrics({ totals: counters({ visitors: 312 }), form_sends: 6, uptime: { share: 1, since: '2026-11-15T00:00:00Z' } });
		expect(siteStats(site, new Date('2026-11-15T02:37:00Z'))).toEqual({ formSends: '6', formShare: '1.9%', uptime: '100%', uptimeFor: '2h 37m' });
		expect(siteStats(metrics({ uptime: { share: 0.9934, since: '2026-11-13T00:00:00Z' } }), new Date('2026-11-15T00:00:00Z'))).toMatchObject({ uptime: '99.3%', uptimeFor: '2d' });
	});

	it('leaves what wasn’t measured unsaid', () => {
		expect(siteStats(metrics(), new Date())).toEqual({ formSends: null, formShare: null, uptime: null, uptimeFor: null });
		expect(siteStats(metrics({ form_sends: 4, totals: counters({ visitors: 0 }) }), new Date())).toMatchObject({ formSends: '4', formShare: null });
	});

	it('lists where visits come from, largest first, as shares', () => {
		expect(sourceRows([{ name: 'Google search', share: 0.28 }, { name: 'Instagram', share: 0.41 }, { name: 'Direct', share: 0.125 }])).toEqual([
			{ name: 'Instagram', value: '41%' },
			{ name: 'Google search', value: '28%' },
			{ name: 'Direct', value: '13%' },
		]);
		expect(sourceRows(null)).toBeNull();
		expect(sourceRows([])).toEqual([]);
	});
});

describe('the traffic bars', () => {
	it('scales each bucket to the busiest, keeps unmeasured ones apart, and finds the peak', () => {
		const buckets = [counters({ at: '2026-11-14T08:00:00Z', requests: 6 }), counters({ at: '2026-11-14T09:00:00Z', requests: 126 }), counters({ at: '2026-11-14T10:00:00Z', requests: null }), counters({ at: '2026-11-14T11:00:00Z', requests: 0 })] as MetricsBucket[];
		expect(trafficBars(buckets, 'UTC')).toEqual({
			bars: [
				{ at: '08:00', share: 6 / 126, count: 6 },
				{ at: '09:00', share: 1, count: 126 },
				{ at: '10:00', share: null, count: null },
				{ at: '11:00', share: 0, count: 0 },
			],
			peak: { at: '09:00', count: 126 },
		});
		expect(trafficBars([], 'UTC')).toEqual({ bars: [], peak: null });
	});

	it('counts visits instead, for a site', () => {
		const buckets = [counters({ at: '2026-11-14T08:00:00Z', requests: 90, visitors: 12 }), counters({ at: '2026-11-14T09:00:00Z', requests: 40, visitors: 48 })] as MetricsBucket[];
		expect(trafficBars(buckets, 'UTC', 'visitors')).toEqual({ bars: [{ at: '08:00', share: 12 / 48, count: 12 }, { at: '09:00', share: 1, count: 48 }], peak: { at: '09:00', count: 48 } });
	});
});

describe('the resources', () => {
	it('adds the app’s containers up: memory against its limit, CPU, bandwidth', () => {
		const usage: ContainerUsage[] = [
			{ service: 'web', container_id: 'a', stats: { cpu_percent: 3, memory_usage_bytes: 61 * 1024 * 1024, memory_limit_bytes: 256 * 1024 * 1024, memory_percent: 24, net_rx_bytes: 12 * 1024 * 1024, net_tx_bytes: 6 * 1024 * 1024 } },
			{ service: 'db', container_id: 'b', stats: null },
		];
		expect(resourceRows(usage)).toEqual({ memory: '61 / 256 MB', cpu: '3%', bandwidth: '18 MB' });
		expect(resourceRows([])).toEqual({ memory: null, cpu: null, bandwidth: null });
	});
});

describe('live analytics and browser observability', () => {
	it('formats pageviews, unique visitors, top pages, and client errors', async () => {
		const { analyticsSummary, topPageRows, clientErrorRows } = await import('./monitor');
		const metrics = {
			range: '24h' as const,
			step: '1h',
			buckets: [],
			totals: { visitors: 42, requests: 120, errors_5xx: 0, errors_4xx: 0, p50_ms: 40, p95_ms: 190 },
			previous_totals: { visitors: null, requests: null, errors_5xx: null, errors_4xx: null, p50_ms: null, p95_ms: null },
			pageviews: 1500,
			unique_visitors: 320,
			client_error_count: 3,
			p95_load_ms: 480,
			top_pages: [
				{ path: '/about', views: 120 },
				{ path: '/', views: 1200 },
			],
			client_errors: [{ message: 'TypeError: boom', path: '/checkout', count: 3, last_seen: '2026-12-16T06:00:00Z' }],
		};
		expect(analyticsSummary(metrics)).toEqual({
			pageviews: '1,500',
			uniqueVisitors: '320',
			clientErrorCount: '3',
			p95Load: '480 ms',
		});
		expect(topPageRows(metrics.top_pages)).toEqual([
			{ path: '/', value: '1,200' },
			{ path: '/about', value: '120' },
		]);
		expect(clientErrorRows(metrics.client_errors)).toEqual([
			{ message: 'TypeError: boom', path: '/checkout', count: '3', lastSeen: '2026-12-16T06:00:00Z' },
		]);
	});
});
