import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import ThinkingTimeline from './ThinkingTimeline.svelte';

describe('what the crew is doing now', () => {
	it('stays one line in a narrow chat, however long the name', async () => {
		const target = document.createElement('div');
		target.setAttribute('data-nv-root', '');
		target.style.width = '240px';
		document.body.append(target);
		const step = { tool: 'Memberi nama aplikasi', target: 'Kasir Kopi Teduh Senopati' };
		await render(ThinkingTimeline, { target, props: { steps: [step], working: true, labels: { working: 'Memberi nama aplikasi: Kasir Kopi Teduh Senopati' } } });
		const line = target.querySelector('.tl-trigger')!;
		expect(line.getBoundingClientRect().height).toBeLessThanOrEqual(30);
		expect(line.getBoundingClientRect().right).toBeLessThanOrEqual(target.getBoundingClientRect().right);
		expect(target.querySelector('.tl-chev')!.getBoundingClientRect().right).toBeLessThanOrEqual(line.getBoundingClientRect().right);
	});
});
