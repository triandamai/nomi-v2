<script lang="ts">
	import { Check, ChevronDown, Film, Frame, Pause, Play } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import ChatView from '$lib/chat/ChatView.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Menu from '$lib/ds/overlays/Menu.svelte';
	import StudioHeader from '$lib/ds/studio/StudioHeader.svelte';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import { formatDurationLabel, formatTimecode, videoSrc } from '$lib/design/video';
	import { exportWithToasts } from '$lib/design/studioExport';
	import type { PageData } from './$types';

	type SceneMeta = { id: string; label: string; start: number; duration: number };

	let { data }: { data: Extract<PageData, { kind: 'video' }> } = $props();

	let pickedVersion = $state<number | null>(null);
	const video = $derived((pickedVersion !== null ? data.studio.allVersions.find((v) => v.version === pickedVersion) : null) ?? data.studio.video);
	const allVersions = $derived(data.studio.allVersions);

	let stage: HTMLIFrameElement | undefined = $state();
	let width = $state(0);
	let playing = $state(true);
	let safeZone = $state(false);
	let timeMs = $state(0);
	let liveMeta = $state<{ width: number; height: number; duration: number; fps: number; scenes: SceneMeta[] } | null>(null);

	const meta = $derived(liveMeta ?? { ...data.studio.meta, scenes: [] });
	const durationMs = $derived(Math.max(100, Math.round(meta.duration * 1000)));

	const stageSize = $derived.by(() => {
		const availW = Math.max(240, Math.min(width - 48, 1000));
		const maxH = 540;
		const ratio = meta.width / Math.max(1, meta.height);
		let w = availW;
		let h = Math.round(w / ratio);
		if (h > maxH) {
			h = maxH;
			w = Math.round(h * ratio);
		}
		return { w: Math.max(200, w), h: Math.max(160, h) };
	});

	function send(payload: Record<string, unknown>) {
		stage?.contentWindow?.postMessage(payload, '*');
	}

	function heard(event: MessageEvent) {
		if (!stage?.contentWindow || event.source !== stage.contentWindow) return;
		const msg = event.data;
		if (!msg || typeof msg !== 'object' || msg.source !== 'nomi-video-runtime') return;
		if (msg.type === 'video-meta') {
			liveMeta = {
				width: typeof msg.width === 'number' && msg.width > 0 ? msg.width : data.studio.meta.width,
				height: typeof msg.height === 'number' && msg.height > 0 ? msg.height : data.studio.meta.height,
				duration: typeof msg.duration === 'number' && msg.duration > 0 ? msg.duration : data.studio.meta.duration,
				fps: typeof msg.fps === 'number' && msg.fps > 0 ? msg.fps : data.studio.meta.fps,
				scenes: Array.isArray(msg.scenes) ? msg.scenes : [],
			};
		} else if (msg.type === 'video-time') {
			if (typeof msg.timeMs === 'number') timeMs = msg.timeMs;
			if (typeof msg.playing === 'boolean') playing = msg.playing;
		}
	}

	function togglePlay() {
		const next = !playing;
		playing = next;
		send({ type: next ? 'video-play' : 'video-pause' });
	}

	function seekTo(nextMs: number) {
		const clamped = Math.max(0, Math.min(nextMs, durationMs));
		timeMs = clamped;
		playing = false;
		send({ type: 'video-seek', timeMs: clamped });
	}

	function toggleSafeZone() {
		safeZone = !safeZone;
		send({ type: 'video-safe-zone', enabled: safeZone });
	}

	function selectVersion(version: number) {
		pickedVersion = version;
		liveMeta = null;
		timeMs = 0;
		playing = true;
		safeZone = false;
	}

	let approved = $state<number | null>(null);
	const approvedVersion = $derived(approved ?? data.studio.approval?.version ?? null);
	let approving = $state(false);
	async function approve() {
		if (!video || approving) return;
		approving = true;
		const response = await fetch(`/chat/${data.project.session_id}/api/design/approval`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ version: video.version }),
		}).catch(() => null);
		approving = false;
		if (response?.ok) approved = video.version;
		else toasts.show({ kind: 'error', title: m.studio_approve_failed() });
	}

	const exportMp4 = () => video && void exportWithToasts(data.project.session_id, video.version, 'mp4');
	const versionItems = $derived(
		allVersions.map((v) => ({
			label: m.studio_video_version_pick({ version: String(v.version) }),
			onselect: () => selectVersion(v.version),
		})),
	);
</script>

<svelte:head><title>{data.project.name} · {m.app_name()}</title></svelte:head>
<svelte:window onmessage={heard} />

<div class="flex h-full min-h-0">
	<section aria-label={m.studio_video()} class="flex min-w-0 flex-1 flex-col">
		{#if video}
			<StudioHeader
				title={data.project.name}
				sub={m.studio_video_sub({ duration: formatDurationLabel(meta.duration), fps: String(meta.fps), version: String(video.version) })}
			>
				{#snippet actions()}
					{#if allVersions.length > 1}
						<Menu items={versionItems} align="end">
							{#snippet trigger(props)}
								<Button variant="secondary" label={m.studio_video_version_pick({ version: String(video.version) })} iconEnd={ChevronDown} {...props} />
							{/snippet}
						</Menu>
					{/if}
					<Button
						variant={safeZone ? 'inverse' : 'secondary'}
						label={m.studio_video_safe_zone()}
						iconStart={Frame}
						aria-pressed={safeZone}
						onclick={toggleSafeZone}
					/>
					<Button variant="secondary" label={m.studio_export_mp4()} iconEnd={Film} onclick={exportMp4} />
					{#if approvedVersion === video.version}
						<span class="inline-flex items-center gap-1.5 text-ui text-text-2">
							<Check size={14} aria-hidden="true" />{m.studio_approved_version({ version: String(video.version) })}
						</span>
					{:else}
						<Button label={m.studio_approve_version({ version: String(video.version) })} iconEnd={Check} loading={approving} onclick={approve} />
					{/if}
				{/snippet}
			</StudioHeader>

			<div bind:clientWidth={width} class="flex min-h-0 flex-1 flex-col items-center justify-center gap-4 overflow-y-auto p-6">
				{#if width > 0}
					<div
						style="width: {stageSize.w}px; height: {stageSize.h}px"
						class="shrink-0 overflow-hidden rounded-sm bg-surface-2 outline -outline-offset-1 outline-border"
					>
						<iframe
							bind:this={stage}
							title={video.title}
							sandbox="allow-scripts"
							src={videoSrc(video.preview_token)}
							onload={() => {
								send({ type: 'video-meta-request' });
								if (safeZone) send({ type: 'video-safe-zone', enabled: true });
							}}
							class="size-full border-0"
						></iframe>
					</div>
				{/if}

				<div class="flex w-full max-w-2xl flex-col gap-2 rounded-sm border border-border bg-surface px-3.5 py-2.5">
					<div class="flex items-center gap-3">
						<Button
							variant="secondary"
							label={playing ? m.studio_video_pause() : m.studio_video_play()}
							iconStart={playing ? Pause : Play}
							onclick={togglePlay}
						/>
						<input
							type="range"
							aria-label={m.studio_video()}
							min={0}
							max={durationMs}
							step={Math.max(10, Math.round(1000 / Math.max(10, meta.fps)))}
							value={Math.min(timeMs, durationMs)}
							oninput={(e) => seekTo(Number((e.currentTarget as HTMLInputElement).value))}
							class="h-1.5 min-w-0 flex-1 cursor-pointer accent-accent"
						/>
						<span class="shrink-0 font-mono text-caption text-text-2 tabular-nums">
							{formatTimecode(timeMs)} / {formatTimecode(durationMs)}
						</span>
					</div>

					{#if meta.scenes.length > 0}
						<div class="flex flex-wrap gap-1.5 pt-0.5">
							{#each meta.scenes as scene, idx (scene.id || idx)}
								{@const active = timeMs / 1000 >= scene.start && timeMs / 1000 < scene.start + scene.duration}
								<button
									type="button"
									onclick={() => seekTo(scene.start * 1000)}
									class={[
										'cursor-pointer rounded-xs px-2 py-0.5 text-caption transition-colors',
										active
											? 'bg-accent-bg font-medium text-accent'
											: 'bg-surface-2 text-text-2 hover:text-text',
									]}
								>
									{scene.label} · {formatDurationLabel(scene.start)}
								</button>
							{/each}
						</div>
					{/if}
				</div>
			</div>
		{:else}
			<StudioHeader title={data.project.name} sub={m.studio_video_making()} />
			<div role="status" class="m-auto flex max-w-96 flex-col items-center gap-2 p-8 text-center">
				<Mascot agent="sora" size={32} live />
				<p class="text-body font-medium text-text">{m.studio_video_empty_title()}</p>
				<p class="text-ui text-text-2">{m.studio_video_empty_body()}</p>
			</div>
		{/if}
	</section>

	<aside aria-label={m.studio_sora_panel()} class="flex w-90 shrink-0 flex-col border-l border-border max-lg:hidden">
		<div class="flex h-13.25 shrink-0 items-center gap-2 border-b border-border px-4 pb-px">
			<Mascot agent="sora" size={20} live />
			<span class="text-ui font-medium text-text">Sora</span>
			{#if video}<span class="truncate font-mono text-label text-text-3">{m.studio_version({ version: video.version })}</span>{/if}
		</div>
		<div class="flex min-h-0 flex-1 flex-col"><ChatView {data} pane /></div>
	</aside>
</div>
