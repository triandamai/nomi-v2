<script lang="ts">
	import { Check, Download } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import ChatView from '$lib/chat/ChatView.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import StudioHeader from '$lib/ds/studio/StudioHeader.svelte';
	import StudioSceneRow from '$lib/ds/studio/StudioSceneRow.svelte';
	import StudioPlayerControls from '$lib/ds/studio/StudioPlayerControls.svelte';
	import StudioNotes from '$lib/ds/studio/StudioNotes.svelte';
	import PhoneBackBar from '$lib/ds/chrome/PhoneBackBar.svelte';
	import NavBar from '$lib/ds/mobile/NavBar.svelte';
	import PhoneButton from '$lib/ds/mobile/PhoneButton.svelte';
	import PhoneAskBar from '$lib/ds/projects/PhoneAskBar.svelte';
	import { phoneScreen } from '$lib/ds/shells/phoneScreen.svelte';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import { clock, readVideoState, sceneLength, videoLength, videoSpec, videoSrc, type VideoState } from '$lib/design/video';
	import { exportWithToasts } from '$lib/design/studioExport';
	import { approveVersion } from '$lib/design/studioApprove';
	import { phoneView } from '$lib/phone.svelte';
	import type { PageData } from './$types';

	// Flow / Video Maker Studio — A video from Sora (dVvzU), Screen / Watch it (j2hkNi): the Studio
	// header (Export MP4, Approve), the scenes down the side (220), the video (the version's own page,
	// sandboxed, played by the video runtime), its controls and the scene's notes, and Sora's chat
	// beside it (360). The runtime reports where the video is; until it does, the page's own outline
	// (read on the server) fills the scenes and the length. On a phone it's the pen's own screen (Flow /
	// Mobile Video Maker Studio skj4u, Screen / Watch it vTVlA): back to Projects, the title at 22, the
	// video the screen's width, its controls, the scenes, the scene's notes, Export MP4 · Approve and
	// Sora's ask bar, which opens the video's chat under its own nav bar (Ask for a change iGdVU).
	let { data }: { data: Extract<PageData, { kind: 'video' }> } = $props();

	const video = $derived(data.studio.video);
	let live = $state<VideoState | null>(null);
	const shown = $derived(live ?? (data.studio.outline ? { ...data.studio.outline, time: 0, playing: false, scene: '' } : null));
	const scenes = $derived(shown?.scenes ?? []);
	const current = $derived(scenes.findLastIndex((scene) => (shown?.time ?? 0) >= scene.start));
	const scene = $derived(current >= 0 ? scenes[current] : null);

	let frame: HTMLIFrameElement | undefined = $state();
	let width = $state(0);
	let height = $state(0);
	let below = $state(0);
	const aspect = $derived(shown ? shown.width / shown.height : 16 / 9);
	const guess = () => data.phone;
	const phone = phoneView(guess());
	// The frame fills the player's width, and on a desktop also fits its height above the controls
	// and notes; on a phone the page scrolls, so only the width counts.
	const frameWidth = $derived(Math.max(0, phone.current ? Math.min(width, 400 * aspect) : Math.min(width - 48, Math.max(160, height - 48 - 14 - below) * aspect)));
	let asking = $state(false);
	const screen = phoneScreen();
	$effect(() => {
		screen.inside = phone.current;
		return () => (screen.inside = false);
	});
	const columnWidth = $derived(Math.min(width - 48, Math.max(frameWidth, 480)));

	function send(action: 'play' | 'pause' | 'seek' | 'state', ms?: number) {
		frame?.contentWindow?.postMessage({ type: 'nomi-video', action, ms }, '*');
	}
	function seek(ms: number) {
		if (live) live = { ...live, time: ms };
		send('seek', ms);
	}
	function restart() {
		seek(0);
		send('play');
	}
	function onmessage(event: MessageEvent) {
		if (!frame || event.source !== frame.contentWindow) return;
		const state = readVideoState(event.data);
		if (state) live = state;
	}

	let approved = $state<number | null>(null);
	const approvedVersion = $derived(approved ?? data.studio.approval?.version ?? null);
	let approving = $state(false);
	async function approve() {
		if (!video || approving) return;
		approving = true;
		const kept = await approveVersion(data.project.session_id, video.version);
		approving = false;
		if (kept) approved = video.version;
		else toasts.show({ kind: 'error', title: m.studio_approve_failed() });
	}

	const sub = $derived.by(() => {
		if (!video) return m.studio_video_making();
		const length = videoLength(shown?.duration ?? 0);
		const version = String(video.version);
		return scenes.length === 1 ? m.studio_video_sub_one({ length, version }) : m.studio_video_sub({ count: String(scenes.length), length, version });
	});
</script>

<svelte:head><title>{data.project.name} · {m.app_name()}</title></svelte:head>
<svelte:window {onmessage} />

{#if phone.current && asking}
	<div class="flex h-full min-h-0 flex-col bg-bg">
		<NavBar title={data.project.name} who={{ agent: 'sora', name: 'Sora' }} onback={() => (asking = false)} />
		<div class="flex min-h-0 flex-1 flex-col"><ChatView {data} pane placeholder={m.studio_message_sora()} /></div>
	</div>
{:else if phone.current}
	<section aria-label={m.studio_video()} class="flex h-full min-h-0 flex-col bg-bg">
		<PhoneBackBar label={m.nav_projects()} href="/projects" />
		<div class="flex flex-col gap-1 px-5 pt-1 pb-3.5">
			<h1 class="text-phone-display font-semibold tracking-phone-display text-text">{data.project.name}</h1>
			<p class="font-mono text-label text-text-3">{sub}</p>
		</div>
		{#if video && shown}
			<div class="flex min-h-0 flex-1 flex-col overflow-y-auto">
				<div class="px-4">
					<div bind:clientWidth={width} class="flex justify-center">
					{#if width > 0}
						<iframe
							bind:this={frame}
							title={m.studio_video_frame({ title: data.project.name })}
							sandbox="allow-scripts"
							src={videoSrc(video.preview_token)}
							onload={() => send('state')}
							style="width: {frameWidth}px; height: {Math.round(frameWidth / aspect)}px"
							class="shrink-0 rounded-md border-0 bg-surface-2"
						></iframe>
					{/if}
					</div>
				</div>
				<div class="px-4 py-2">
					<StudioPlayerControls
						time={shown.time}
						duration={shown.duration}
						playing={shown.playing}
						{scenes}
						spec={videoSpec(shown.width, shown.height, shown.fps)}
						onplay={() => send('play')}
						onpause={() => send('pause')}
						onrestart={restart}
						onseek={seek}
						onfullscreen={() => void frame?.requestFullscreen?.()}
					/>
				</div>
				<nav aria-label={m.studio_scenes()} class="flex flex-col gap-0.5 px-4">
					{#each scenes as item, index (item.id || index)}
						<StudioSceneRow number={index + 1} at={clock(item.start)} name={item.name} length={sceneLength(item.duration)} current={index === current} onpick={() => seek(item.start)} />
					{/each}
				</nav>
				{#if scene}
					<div class="px-4 py-2.5">
						<StudioNotes label={m.studio_scene_notes({ number: String(current + 1), name: scene.name, length: sceneLength(scene.duration) })} none={m.studio_scene_notes_none()} notes={scene.notes} />
					</div>
				{/if}
				<div class="flex-1"></div>
			</div>
			<div class="flex gap-2 px-4 py-2">
				<PhoneButton variant="secondary" label={m.studio_export_mp4()} icon={Download} onclick={() => void exportWithToasts(data.project.session_id, video.version, 'mp4')} />
				{#if approvedVersion === video.version}
					<PhoneButton variant="secondary" label={m.studio_approved()} icon={Check} disabled />
				{:else}
					<PhoneButton label={m.studio_phone_approve()} icon={Check} disabled={approving} onclick={approve} />
				{/if}
			</div>
		{:else}
			<div role="status" class="m-auto flex max-w-80 flex-col items-center gap-2 p-8 text-center">
				<Mascot agent="sora" size={32} live />
				<p class="text-phone font-medium text-text">{m.studio_video_empty_title()}</p>
				<p class="text-phone-sm text-text-2">{m.studio_video_empty_body()}</p>
			</div>
		{/if}
		<div class="px-4 pt-1 pb-2"><PhoneAskBar agent="sora" label={m.studio_ask_sora()} onask={() => (asking = true)} /></div>
	</section>
{:else}
<div class="flex h-full min-h-0">
	<section aria-label={m.studio_video()} class="flex min-w-0 flex-1 flex-col">
		<StudioHeader title={data.project.name} {sub}>
			{#snippet actions()}
				{#if video}
					<Button variant="secondary" label={m.studio_export_mp4()} iconEnd={Download} onclick={() => void exportWithToasts(data.project.session_id, video.version, 'mp4')} />
					{#if approvedVersion === video.version}
						<span class="inline-flex items-center gap-1.5 text-ui text-text-2"><Check size={14} aria-hidden="true" />{m.studio_approved_version({ version: String(video.version) })}</span>
					{:else}
						<Button label={m.studio_approve_version({ version: String(video.version) })} iconEnd={Check} loading={approving} onclick={approve} />
					{/if}
				{/if}
			{/snippet}
		</StudioHeader>
		{#if video && shown}
			<div class="flex min-h-0 flex-1">
				<nav aria-label={m.studio_scenes()} class="flex w-55 shrink-0 flex-col gap-0.5 overflow-y-auto border-r border-border py-3 pr-1.75 pl-2">
					<h2 class="px-2.5 pt-1 pb-1.5 font-mono text-label tracking-label text-text-3 uppercase">{m.studio_scenes()}</h2>
					{#each scenes as item, index (item.id || index)}
						<StudioSceneRow number={index + 1} at={clock(item.start)} name={item.name} length={sceneLength(item.duration)} current={index === current} onpick={() => seek(item.start)} />
					{/each}
				</nav>
				<div bind:clientWidth={width} bind:clientHeight={height} class="flex min-h-0 min-w-0 flex-1 flex-col items-center gap-3.5 overflow-y-auto p-6">
					{#if width > 0}
						<iframe
							bind:this={frame}
							title={m.studio_video_frame({ title: data.project.name })}
							sandbox="allow-scripts"
							src={videoSrc(video.preview_token)}
							onload={() => send('state')}
							style="width: {frameWidth}px; height: {Math.round(frameWidth / aspect)}px"
							class="shrink-0 rounded-md border-0 bg-surface-2"
						></iframe>
						<div bind:clientHeight={below} class="flex shrink-0 flex-col gap-3.5" style="width: {columnWidth}px">
							<StudioPlayerControls
								time={shown.time}
								duration={shown.duration}
								playing={shown.playing}
								{scenes}
								spec={videoSpec(shown.width, shown.height, shown.fps)}
								onplay={() => send('play')}
								onpause={() => send('pause')}
								onrestart={restart}
								onseek={seek}
								onfullscreen={() => void frame?.requestFullscreen?.()}
							/>
							{#if scene}
								<StudioNotes
									label={m.studio_scene_notes({ number: String(current + 1), name: scene.name, length: sceneLength(scene.duration) })}
									none={m.studio_scene_notes_none()}
									notes={scene.notes}
								/>
							{/if}
						</div>
					{/if}
				</div>
			</div>
		{:else}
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
{/if}
