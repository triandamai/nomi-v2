<script lang="ts">
	import { AlertTriangle } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import { failedStep } from '$lib/projects/publishSteps';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import { sanitizeUiError } from '../panels/plainError';
	import type { FailedPublish } from '../phone';

	type Props = {
		failure: FailedPublish & { current: boolean };
		onlog: () => void;
		onfix: () => void;
	};

	let { failure, onlog, onfix }: Props = $props();

	const step = $derived(failedStep(failure.step));
	const lead = $derived(
		!failure.current ? m.pb_failed_past({ step }) : failure.live ? m.pb_failed_said_live({ step, number: failure.live }) : m.pb_failed_first({ step }),
	);
	const meta = $derived(
		[failure.number > 0 ? m.projects_deploy({ number: failure.number }) : null, m.pb_failed_step({ step }), failure.elapsed].filter(Boolean).join(' · '),
	);
</script>

<div class="pf">
	<p class="pf-lead">{lead}</p>
	<div class="pf-card" role={failure.current ? 'alert' : undefined}>
		<div class="pf-body">
			<div class="pf-head">
				<span class="pf-ic" aria-hidden="true"><Icon icon={AlertTriangle} size={15} /></span>
				<strong class="pf-title">{m.pb_build_failed()}</strong>
				<Badge tone="danger">{step}</Badge>
			</div>
			{#if failure.message}
				<p class="pf-reason">{sanitizeUiError(failure.message, m.deploy_failed_body())}</p>
			{/if}
			<span class="pf-meta">{meta}</span>
		</div>
		{#if failure.current}
			<div class="pf-foot">
				<Button variant="secondary" size="sm" onclick={onlog}><span>{m.pb_view_log()}</span></Button>
				<Button variant="primary" size="sm" onclick={onfix}><span>{m.pb_fix_it()}</span></Button>
			</div>
		{/if}
	</div>
</div>

<style>
	.pf {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.pf-lead {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text);
	}

	.pf-card {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid color-mix(in oklab, var(--nv-danger) 35%, var(--nv-border));
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.pf-body {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px 16px;
	}

	.pf-head {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.pf-ic {
		display: inline-flex;
		color: var(--nv-danger);
	}

	.pf-title {
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.pf-reason {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.pf-meta {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.pf-foot {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding: 12px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	@container (max-width: 300px) {
		.pf-foot {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
		}

		.pf-foot :global(.nv-btn) {
			width: 100%;
		}
	}

	@media (max-width: 640px), (pointer: coarse) {
		.pf-foot {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
		}

		.pf-foot :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}
</style>
