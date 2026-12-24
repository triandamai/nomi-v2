import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import '$lib/ui/tokens.css';
import SettingsScreenFixture from '$lib/settings/SettingsScreenFixture.svelte';

const line = (node: Element, side: 'top' | 'bottom') => getComputedStyle(node).getPropertyValue(`border-${side}-width`);

describe('SettingsScreen', () => {
	it.each([false, true])('puts one line between titled sections and none between rows (phone: %s)', async (phone) => {
		const { container } = await render(SettingsScreenFixture, { props: { phone } });
		expect([...container.querySelectorAll('section')].map((section) => line(section, 'top'))).toEqual(['0px', '0px', '1px']);
		for (const node of container.querySelectorAll('.sr-row, .sg-head, .sg-rows')) expect([line(node, 'top'), line(node, 'bottom')]).toEqual(['0px', '0px']);
	});

	it('leaves the line to the tabs when a section comes right after them', async () => {
		const { container } = await render(SettingsScreenFixture, { props: { tabs: true } });
		expect([...container.querySelectorAll('section')].map((section) => line(section, 'top'))).toEqual(['0px', '0px', '1px']);
	});
});
