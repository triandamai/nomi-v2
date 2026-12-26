import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import WorkspaceModeSwitch from './WorkspaceModeSwitch.svelte';

describe('WorkspaceModeSwitch', () => {
	it('renders consistent Crew and App tabs with keyboard navigation and callbacks', async () => {
		const onSelect = vi.fn();
		const host = document.createElement('div');
		host.setAttribute('data-nv-root', '');
		host.setAttribute('data-theme', 'dark');
		host.style.width = '240px';
		document.body.append(host);
		const { container } = await render(WorkspaceModeSwitch, {
			target: host,
			props: { active: 'crew', onSelect },
		});

		const crewTab = page.getByRole('tab', { name: 'Crew' });
		const appTab = page.getByRole('tab', { name: 'App' });
		await expect.element(crewTab).toHaveAttribute('aria-selected', 'true');
		await expect.element(appTab).toHaveAttribute('aria-selected', 'false');

		const track = container.querySelector('[data-workspace-mode-switch]') as HTMLElement;
		expect(Math.round(track.getBoundingClientRect().height)).toBe(38);

		await appTab.click();
		expect(onSelect).toHaveBeenCalledWith('app');

		(crewTab.element() as HTMLElement).focus();
		await userEvent.keyboard('{ArrowRight}');
		expect(onSelect).toHaveBeenLastCalledWith('app');
	});
});
