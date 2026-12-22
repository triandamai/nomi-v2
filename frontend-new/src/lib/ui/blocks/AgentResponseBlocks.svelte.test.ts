import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import ApprovalCard from './ApprovalCard.svelte';
import ChartCard from './ChartCard.svelte';
import ClarifyCard from './ClarifyCard.svelte';
import CodeDiffCard from './CodeDiffCard.svelte';
import CrewActionCard from './CrewActionCard.svelte';
import DataViewCard from './DataViewCard.svelte';
import InteractiveFormCard from './InteractiveFormCard.svelte';
import MediaBlock from './MediaBlock.svelte';
import PlanRunCard from './PlanRunCard.svelte';
import RunStateCard from './RunStateCard.svelte';

function inRoot(width = 390, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	document.body.append(host);
	return host;
}

describe('v4 agent response blocks', () => {
	it('switches ChartCard between chart and accessible table views', async () => {
		const host = inRoot(390);
		await render(ChartCard, {
			target: host,
			props: {
				title: 'Weekly orders',
				chart: 'bar',
				labels: ['Mon', 'Tue'],
				series: [{ name: 'QRIS', values: [40, 65] }],
			},
		});
		expect(host.querySelector('table')).toBeNull();
		await userEvent.click(page.getByRole('radio', { name: 'Table' }));
		expect(host.querySelector('table')).not.toBeNull();
		expect(host.textContent).toContain('65');
		host.remove();
	});

	it('fires Approve and opens details sheet in ApprovalCard when more than 4 fields exist', async () => {
		const host = inRoot(390, 'light');
		const onApprove = vi.fn();
		await render(ApprovalCard, {
			target: host,
			props: {
				agent: 'tara',
				title: 'Send invoice',
				status: 'pending',
				fields: [
					{ key: 'a', value: '1' },
					{ key: 'b', value: '2' },
					{ key: 'c', value: '3' },
					{ key: 'd', value: '4' },
					{ key: 'e', value: '5' },
				],
				onApprove,
			},
		});
		await userEvent.click(page.getByRole('button', { name: 'Review' }));
		expect(host.querySelector('[role="dialog"]')).not.toBeNull();
		await userEvent.click(page.getByRole('button', { name: 'Approve' }).last());
		expect(onApprove).toHaveBeenCalledTimes(1);
		host.remove();
	});

	it('steps through ClarifyCard questions and submits answers', async () => {
		const host = inRoot(390);
		const onSubmit = vi.fn();
		await render(ClarifyCard, {
			target: host,
			props: {
				kind: 'questions',
				title: 'Details',
				questions: [
					{ topic: 'Q1', title: 'Which month?', options: [{ title: 'October' }, { title: 'November' }] },
				],
				onSubmit,
			},
		});
		await userEvent.click(page.getByRole('radio', { name: 'October' }));
		await userEvent.click(page.getByRole('button', { name: 'Send answers' }));
		expect(onSubmit).toHaveBeenCalledWith([['October']]);
		host.remove();
	});

	it('validates required fields on InteractiveFormCard before submitting', async () => {
		const host = inRoot(390);
		const onSubmitForm = vi.fn();
		await render(InteractiveFormCard, {
			target: host,
			props: {
				kind: 'form',
				title: 'Pickup',
				fields: [{ key: 'shop', label: 'Shop name', type: 'text', required: true }],
				onSubmitForm,
			},
		});
		await userEvent.click(page.getByRole('button', { name: 'Send details' }));
		expect(onSubmitForm).not.toHaveBeenCalled();
		expect(host.textContent).toContain('Enter shop name');
		host.remove();
	});

	it('triggers PlanRunCard run modes and MediaBlock memory undo', async () => {
		const host = inRoot(390);
		const onRun = vi.fn();
		const onUndoMemory = vi.fn();
		await render(PlanRunCard, {
			target: host,
			props: {
				title: 'Promo launch',
				state: 'proposed',
				steps: [{ label: 'Step 1', state: 'waiting' }],
				onRun,
			},
		});
		await userEvent.click(page.getByRole('button', { name: 'Start plan' }));
		expect(onRun).toHaveBeenCalledWith('run');

		await render(MediaBlock, {
			target: host,
			props: {
				kind: 'memory',
				memoryMode: 'saved',
				facts: ['Open until 22:00'],
				onUndoMemory,
			},
		});
		await userEvent.click(page.getByRole('button', { name: 'Undo' }));
		expect(onUndoMemory).toHaveBeenCalledTimes(1);
		host.remove();
	});

	it('keeps DataViewCard comparison and RunStateCard free of horizontal overflow at 320px', async () => {
		const host = inRoot(320);
		await render(DataViewCard, {
			target: host,
			props: {
				kind: 'comparison',
				title: 'Options',
				options: ['Nomi POS', 'Legacy Register', 'Spreadsheet'],
				comparisonRows: [{ label: 'Auto QRIS', values: ['Yes', 'No', 'Manual'] }],
				recommended: 0,
				verdict: 'Nomi POS saves time.',
			},
		});
		const compareCards = host.querySelector('.dv-compare-cards') as HTMLElement;
		expect(getComputedStyle(compareCards).display).toBe('flex');
		expect(host.querySelectorAll('.dv-opt-card')).toHaveLength(3);

		await render(RunStateCard, {
			target: host,
			props: {
				kind: 'failed',
				title: 'Couldn’t finish that reply',
				body: 'Try again or switch models.',
				primaryLabel: 'Try again',
			},
		});
		expect(host.scrollWidth).toBeLessThanOrEqual(320);
		host.remove();
	});

	it('renders balanced mobile footers on DataViewCard card and PlanRunCard inline at 390px', async () => {
		const host = inRoot(390, 'light');
		await render(DataViewCard, {
			target: host,
			props: {
				kind: 'card',
				eyebrow: 'Expense saved',
				title: 'Oat milk restock',
				subtitle: 'Paid from Petty Cash',
				highlight: { label: 'Amount', value: 'Rp 450.000' },
				fields: [
					{ label: 'Category', value: 'Ingredients' },
					{ label: 'Date', value: '16 Dec 2026' },
					{ label: 'Receipt', value: 'nota-oat.pdf' },
				],
				actions: [{ label: 'Undo expense', message: 'undo', variant: 'secondary' }],
				link: { label: 'Open cashbook', href: '#ledger' },
				tone: 'positive',
			},
		});
		const cardBtns = Array.from(host.querySelectorAll('.dv-card-foot .nv-btn')) as HTMLElement[];
		expect(cardBtns).toHaveLength(2);
		expect(Math.abs(cardBtns[0].getBoundingClientRect().top - cardBtns[1].getBoundingClientRect().top)).toBeLessThanOrEqual(2);
		expect(Math.abs(cardBtns[0].getBoundingClientRect().width - cardBtns[1].getBoundingClientRect().width)).toBeLessThanOrEqual(2);

		await render(PlanRunCard, {
			target: host,
			props: {
				title: 'Launch promo',
				version: 2,
				state: 'proposed',
				steps: [{ label: 'Step 1', state: 'waiting' }],
				onKeepPlanning: () => {},
				onRun: () => {},
			},
		});
		const planBtns = Array.from(host.querySelectorAll('.pl-foot .nv-btn')) as HTMLElement[];
		expect(planBtns).toHaveLength(3);
		expect(Math.abs(planBtns[0].getBoundingClientRect().top - planBtns[1].getBoundingClientRect().top)).toBeLessThanOrEqual(2);
		expect(planBtns[2].getBoundingClientRect().width).toBeGreaterThan(300);
		expect(planBtns[2].getBoundingClientRect().top).toBeGreaterThan(planBtns[0].getBoundingClientRect().bottom);
		host.remove();
	});

	it('hides raw shell logs behind Show log and humanizes ApprovalCard tool names', async () => {
		const host = inRoot(390);
		await render(CodeDiffCard, {
			target: host,
			props: {
				kind: 'shell',
				summary: 'Publishing your web app',
				command: 'npm run build:cf',
				output: 'built in 2.4s',
				exitCode: 0,
			},
		});
		expect(host.textContent).toContain('Publishing your web app');
		expect(host.textContent).not.toContain('built in 2.4s');
		await userEvent.click(page.getByRole('button', { name: 'Show log' }));
		expect(host.textContent).toContain('built in 2.4s');

		await render(ApprovalCard, {
			target: host,
			props: {
				agent: 'tara',
				title: 'Send invoice',
				tool: 'gmail.send_message',
				status: 'pending',
			},
		});
		expect(host.textContent).toContain('Via Gmail');
		expect(host.textContent).not.toContain('gmail.send_message');
		host.remove();
	});

	it('enforces 44px mobile touch buttons and full-width CTAs at 390px', async () => {
		const host = inRoot(390, 'light');
		await render(CrewActionCard, {
			target: host,
			props: {
				kind: 'connect',
				agent: 'tara',
				service: 'Google Workspace',
				reason: 'Needs Calendar and Gmail.',
				scopes: ['Calendar', 'Gmail'],
			},
		});
		const connectBtn = host.querySelector('.nv-btn') as HTMLElement;
		const connectRect = connectBtn.getBoundingClientRect();
		expect(connectRect.height).toBeGreaterThanOrEqual(44);
		expect(connectRect.width).toBeGreaterThan(300);

		await render(ApprovalCard, {
			target: host,
			props: {
				agent: 'tara',
				title: 'Send invoice',
				status: 'pending',
				fields: [{ key: 'To', value: 'siti@kopikita.id' }],
			},
		});
		const footerBtns = Array.from(host.querySelectorAll('.ap-actions .nv-btn')) as HTMLElement[];
		expect(footerBtns).toHaveLength(2);
		for (const btn of footerBtns) {
			expect(btn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		}
		expect(Math.abs(footerBtns[0].getBoundingClientRect().width - footerBtns[1].getBoundingClientRect().width)).toBeLessThanOrEqual(2);
		host.remove();
	});

	it('renders optional review action and custom aria labels in ApprovalCard with 2-over-1 mobile footer geometry', async () => {
		await page.viewport(390, 844);
		for (const width of [360, 320]) {
			const host = inRoot(width, 'light');
			const onApprove = vi.fn();
			const onDeny = vi.fn();
			const onReview = vi.fn();
			await render(ApprovalCard, {
				target: host,
				props: {
					agent: 'koda',
					title: "Sari's change is ready to publish",
					subtitle: '2 files · asked 14:04',
					status: 'pending',
					fields: [
						{ key: 'Requested by', value: 'Sari Wulandari' },
						{ key: 'Changed files', value: '2 files' },
					],
					approveLabel: 'Publish',
					denyLabel: 'Decline',
					denyAriaLabel: 'Decline Sari Wulandari’s request',
					reviewLabel: 'Review in preview',
					onApprove,
					onDeny,
					onReview,
				},
			});

			const card = host.querySelector('section.ap-card') as HTMLElement;
			expect(card).not.toBeNull();
			const reviewBtn = page.getByRole('button', { name: 'Review in preview' });
			const declineBtn = page.getByRole('button', { name: 'Decline Sari Wulandari’s request' });
			const publishBtn = page.getByRole('button', { name: 'Publish' });

			await expect.element(reviewBtn).toBeVisible();
			await expect.element(declineBtn).toBeVisible();
			await expect.element(publishBtn).toBeVisible();

			const declineRect = declineBtn.element().getBoundingClientRect();
			const reviewRect = reviewBtn.element().getBoundingClientRect();
			const publishRect = publishBtn.element().getBoundingClientRect();

			expect(declineRect.height).toBeGreaterThanOrEqual(44);
			expect(reviewRect.height).toBeGreaterThanOrEqual(44);
			expect(publishRect.height).toBeGreaterThanOrEqual(44);
			expect(Math.abs(declineRect.width - reviewRect.width)).toBeLessThanOrEqual(2);
			expect(publishRect.top).toBeGreaterThanOrEqual(declineRect.bottom - 1);
			expect(publishRect.width).toBeGreaterThan(declineRect.width * 1.6);
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);

			await userEvent.click(reviewBtn);
			await userEvent.click(declineBtn);
			await userEvent.click(publishBtn);
			expect(onReview).toHaveBeenCalledTimes(1);
			expect(onDeny).toHaveBeenCalledTimes(1);
			expect(onApprove).toHaveBeenCalledTimes(1);
			host.remove();
		}
	});

	it('prevents layout shift on CodeDiffCard copy and focuses first invalid field on InteractiveFormCard', async () => {
		const host = inRoot(390);
		await render(CodeDiffCard, {
			target: host,
			props: {
				kind: 'code',
				file: 'src/lib/qris.ts',
				code: 'export const fee = 0;',
			},
		});
		const copyBtn = host.querySelector('.cd-copy') as HTMLElement;
		const widthBefore = Math.round(copyBtn.getBoundingClientRect().width);
		await userEvent.click(copyBtn);
		const widthAfter = Math.round(copyBtn.getBoundingClientRect().width);
		expect(widthAfter).toBe(widthBefore);

		await render(InteractiveFormCard, {
			target: host,
			props: {
				kind: 'form',
				title: 'Store details',
				fields: [{ key: 'shop', label: 'Shop name', type: 'text', required: true }],
			},
		});
		await userEvent.click(page.getByRole('button', { name: 'Send details' }));
		expect(document.activeElement?.tagName).toBe('INPUT');
		expect(document.activeElement?.getAttribute('aria-invalid')).toBe('true');
		host.remove();
	});

	it('survives worst-case long Indonesian copy and huge numbers at 320px without overflow', async () => {
		const host = inRoot(320);
		await render(DataViewCard, {
			target: host,
			props: {
				kind: 'card',
				eyebrow: 'Expense saved',
				title: 'Warung Kopi Nusantara Spesialti Cabang Kemang Timur',
				subtitle: 'administrasi-keuangan-cabang-jakarta-selatan@warungkopinusantara.co.id',
				highlight: { label: 'Total', value: 'Rp 1.250.000.000' },
				actions: [{ label: 'Undo expense', message: 'undo' }],
				link: { label: 'Open cashbook', href: '#ledger' },
			},
		});
		await render(RunStateCard, {
			target: host,
			props: {
				kind: 'summary',
				replacedCount: 142,
			},
		});
		expect(host.scrollWidth).toBeLessThanOrEqual(320);
		host.remove();
	});
});
