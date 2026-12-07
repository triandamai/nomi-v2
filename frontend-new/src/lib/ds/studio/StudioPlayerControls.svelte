<script lang="ts">
	import { Maximize2, Pause, Play, RotateCcw } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';
	import { clock } from '$lib/design/video';

	// Design System / Sora Studio → Deck & video → Studio / Player Controls (SiDD2): under the video in
	// Video Maker Studio, 8 apart. The scrubber (16 tall) is the scenes side by side, 3 apart, each 4
	// tall and as long as the scene: played ones in text, the rest in border-strong, the current one
	// filled up to the playhead (12 round). A range input over it seeks, by pointer or keys. Then the
	// row, 4 apart: Play or Pause (text), Play from the start (text-2), "00:07 / 00:12" in mono (text-2),
	// the render's size and rate in mono (text-3) at the end, and Full screen (text-2). The buttons are
	// the pen's ghost icon buttons in its colours (IconButton's ghost is text-3 and a twin).
	type Scene = { start: number; duration: number };
	type Props = {
		/** Where the video is, in ms. */
		time: number;
		duration: number;
		playing: boolean;
		scenes: Scene[];
		/** "1080p · 30 fps". */
		spec: string;
		onplay: () => void;
		onpause: () => void;
		onrestart: () => void;
		onseek: (ms: number) => void;
		onfullscreen: () => void;
	};
	let { time, duration, playing, scenes, spec, onplay, onpause, onrestart, onseek, onfullscreen }: Props = $props();

	const parts = $derived(scenes.length ? scenes : [{ start: 0, duration }]);
	const played = (scene: Scene) => Math.max(0, Math.min(1, (time - scene.start) / Math.max(1, scene.duration)));
	const currentIndex = $derived(parts.findLastIndex((scene) => time >= scene.start));
</script>

<div class="flex w-full flex-col gap-2">
	<div class="relative flex h-4 w-full items-center gap-0.75 rounded-xs outline-offset-2 has-focus-visible:outline-2 has-focus-visible:outline-focus">
		{#each parts as scene, index (index)}
			<span data-part="scene" style="flex-grow: {Math.max(1, scene.duration)}" class={['relative h-1 basis-0 rounded-full', index < currentIndex ? 'bg-text' : 'bg-border-strong']}>
				{#if index === currentIndex}
					<span class="absolute inset-y-0 left-0 rounded-full bg-text" style="width: {played(scene) * 100}%"></span>
					<span data-part="playhead" class="absolute top-1/2 size-3 -translate-x-1/2 -translate-y-1/2 rounded-full bg-text" style="left: {played(scene) * 100}%"></span>
				{/if}
			</span>
		{/each}
		<input
			type="range"
			min="0"
			max={duration}
			step="100"
			value={time}
			aria-label={m.studio_scrubber()}
			aria-valuetext={m.studio_scrubber_value({ time: clock(time), length: clock(duration) })}
			oninput={(event) => onseek(Number(event.currentTarget.value))}
			class="absolute inset-0 size-full cursor-pointer opacity-0"
		/>
	</div>
	<div class="flex w-full items-center gap-1">
		{#if playing}
			<button type="button" aria-label={m.studio_pause()} onclick={onpause} class="inline-flex size-7.5 shrink-0 cursor-pointer items-center justify-center rounded-sm text-text outline-offset-1 hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-focus pointer-coarse:size-11"><Icon icon={Pause} size={16} /></button>
		{:else}
			<button type="button" aria-label={m.studio_play()} onclick={onplay} class="inline-flex size-7.5 shrink-0 cursor-pointer items-center justify-center rounded-sm text-text outline-offset-1 hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-focus pointer-coarse:size-11"><Icon icon={Play} size={16} /></button>
		{/if}
		<button type="button" aria-label={m.studio_restart()} onclick={onrestart} class="inline-flex size-7.5 shrink-0 cursor-pointer items-center justify-center rounded-sm text-text-2 outline-offset-1 hover:bg-surface-2 hover:text-text focus-visible:outline-2 focus-visible:outline-focus pointer-coarse:size-11"><Icon icon={RotateCcw} size={16} /></button>
		<span class="font-mono text-label text-text-2">{clock(time)} / {clock(duration)}</span>
		<span class="min-w-0 flex-1"></span>
		<span class="font-mono text-label text-text-3">{spec}</span>
		<button type="button" aria-label={m.studio_full_screen()} onclick={onfullscreen} class="inline-flex size-7.5 shrink-0 cursor-pointer items-center justify-center rounded-sm text-text-2 outline-offset-1 hover:bg-surface-2 hover:text-text focus-visible:outline-2 focus-visible:outline-focus pointer-coarse:size-11"><Icon icon={Maximize2} size={16} /></button>
	</div>
</div>
