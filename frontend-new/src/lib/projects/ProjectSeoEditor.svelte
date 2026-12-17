<script lang="ts">
	import { Image, Trash2, Upload } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { ProjectSeoInput } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Segmented from '$lib/ds/inputs/Segmented.svelte';

	type Props = {
		title: string;
		description: string;
		ogTitle: string;
		ogDescription: string;
		ogImageUrl: string;
		twitterCard: 'summary_large_image' | 'summary';
		fallbackTitle?: string;
		fallbackDescription?: string;
		previewHost?: string;
		canEdit?: boolean;
		saving?: boolean;
		uploading?: boolean;
		compact?: boolean;
		onuploadbanner?: (file: File) => void;
		onremovebanner?: () => void;
		onsave?: (seo: ProjectSeoInput) => void;
	};

	let {
		title = $bindable(''),
		description = $bindable(''),
		ogTitle = $bindable(''),
		ogDescription = $bindable(''),
		ogImageUrl = $bindable(''),
		twitterCard = $bindable<'summary_large_image' | 'summary'>('summary_large_image'),
		fallbackTitle = '',
		fallbackDescription = '',
		previewHost = 'your-app.nomi.app',
		canEdit = true,
		saving = false,
		uploading = false,
		compact = false,
		onuploadbanner,
		onremovebanner,
		onsave,
	}: Props = $props();

	let fileInput: HTMLInputElement | undefined = $state();
	let localPreviewUrl = $state<string | null>(null);

	const effectiveTitle = $derived(ogTitle.trim() || title.trim() || fallbackTitle || m.seo_title_placeholder());
	const effectiveDescription = $derived(
		ogDescription.trim() || description.trim() || fallbackDescription || m.seo_description_placeholder(),
	);
	const effectiveImage = $derived(localPreviewUrl || ogImageUrl.trim());
	const isLarge = $derived(twitterCard === 'summary_large_image');

	function onPickFile(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (!file) return;
		if (localPreviewUrl) URL.revokeObjectURL(localPreviewUrl);
		localPreviewUrl = URL.createObjectURL(file);
		onuploadbanner?.(file);
	}

	function handleRemoveBanner() {
		if (localPreviewUrl) {
			URL.revokeObjectURL(localPreviewUrl);
			localPreviewUrl = null;
		}
		ogImageUrl = '';
		onremovebanner?.();
	}

	function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		onsave?.({
			title: title.trim(),
			description: description.trim(),
			og_title: ogTitle.trim(),
			og_description: ogDescription.trim(),
			og_image_url: ogImageUrl.trim(),
			twitter_card: twitterCard,
		});
	}

	$effect(() => {
		if (ogImageUrl && localPreviewUrl) {
			URL.revokeObjectURL(localPreviewUrl);
			localPreviewUrl = null;
		}
	});
</script>

<form onsubmit={handleSubmit} class={['flex flex-col', compact ? 'gap-3' : 'gap-4.5']}>
	<section class="flex flex-col gap-2">
		<div class="flex flex-col gap-0.5">
			<span class="font-mono text-label tracking-label text-text-3 uppercase">{m.seo_preview_label()}</span>
			{#if !compact}
				<p class="text-caption text-text-3">{m.seo_preview_hint()}</p>
			{/if}
		</div>
		{#if isLarge}
			<div class="flex flex-col overflow-hidden rounded-sm bg-bg outline -outline-offset-1 outline-border-strong">
				{#if effectiveImage}
					<img src={effectiveImage} alt="" class="aspect-video w-full bg-surface-2 object-cover" />
				{:else}
					<div class="flex aspect-video w-full items-center justify-center bg-surface-2 text-text-3">
						<Icon icon={Image} size={22} />
					</div>
				{/if}
				<div class="flex flex-col gap-0.5 border-t border-border px-3.5 py-2.5">
					<span class="truncate font-mono text-label text-text-3">{previewHost}</span>
					<span class="truncate text-ui font-medium text-text">{effectiveTitle}</span>
					<span class="line-clamp-2 text-caption text-text-3">{effectiveDescription}</span>
				</div>
			</div>
		{:else}
			<div class="flex overflow-hidden rounded-sm bg-bg outline -outline-offset-1 outline-border-strong">
				{#if effectiveImage}
					<img src={effectiveImage} alt="" class="h-24 w-28 shrink-0 bg-surface-2 object-cover" />
				{:else}
					<span class="inline-flex h-24 w-28 shrink-0 items-center justify-center bg-surface-2 text-text-3">
						<Icon icon={Image} size={20} />
					</span>
				{/if}
				<div class="flex min-w-0 flex-1 flex-col justify-center gap-0.5 px-3.5 py-2.5">
					<span class="truncate font-mono text-label text-text-3">{previewHost}</span>
					<span class="truncate text-ui font-medium text-text">{effectiveTitle}</span>
					<span class="line-clamp-2 text-caption text-text-3">{effectiveDescription}</span>
				</div>
			</div>
		{/if}
	</section>

	<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
		<label class="flex flex-col gap-1">
			<span class="text-caption font-medium text-text-2">{m.seo_title_label()}</span>
			<input
				type="text"
				bind:value={title}
				maxlength="120"
				disabled={!canEdit}
				placeholder={fallbackTitle || m.seo_title_placeholder()}
				class="h-8.5 rounded-sm bg-bg px-2.5 text-ui text-text outline -outline-offset-1 outline-border-strong placeholder:text-text-3 focus:outline-accent disabled:opacity-60"
			/>
		</label>
		<label class="flex flex-col gap-1">
			<span class="text-caption font-medium text-text-2">{m.seo_og_title_label()}</span>
			<input
				type="text"
				bind:value={ogTitle}
				maxlength="120"
				disabled={!canEdit}
				placeholder={m.seo_og_title_placeholder()}
				class="h-8.5 rounded-sm bg-bg px-2.5 text-ui text-text outline -outline-offset-1 outline-border-strong placeholder:text-text-3 focus:outline-accent disabled:opacity-60"
			/>
		</label>
	</div>

	<label class="flex flex-col gap-1">
		<span class="text-caption font-medium text-text-2">{m.seo_description_label()}</span>
		<textarea
			bind:value={description}
			rows="2"
			maxlength="320"
			disabled={!canEdit}
			placeholder={fallbackDescription || m.seo_description_placeholder()}
			class="resize-none rounded-sm bg-bg px-2.5 py-2 text-ui text-text outline -outline-offset-1 outline-border-strong placeholder:text-text-3 focus:outline-accent disabled:opacity-60"
		></textarea>
	</label>

	<label class="flex flex-col gap-1">
		<span class="text-caption font-medium text-text-2">{m.seo_og_description_label()}</span>
		<textarea
			bind:value={ogDescription}
			rows="2"
			maxlength="320"
			disabled={!canEdit}
			placeholder={m.seo_og_description_placeholder()}
			class="resize-none rounded-sm bg-bg px-2.5 py-2 text-ui text-text outline -outline-offset-1 outline-border-strong placeholder:text-text-3 focus:outline-accent disabled:opacity-60"
		></textarea>
	</label>

	<div class="flex flex-col gap-2">
		<div class="flex flex-col gap-0.5">
			<span class="text-caption font-medium text-text-2">{m.seo_banner_label()}</span>
			<span class="text-caption text-text-3">{m.seo_banner_hint()}</span>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			{#if onuploadbanner && canEdit}
				<input
					bind:this={fileInput}
					type="file"
					accept="image/png,image/jpeg,image/webp,image/gif"
					class="sr-only"
					onchange={onPickFile}
				/>
				<Button
					type="button"
					variant="secondary"
					iconStart={Upload}
					label={uploading ? m.seo_banner_uploading() : m.seo_banner_upload()}
					loading={uploading}
					onclick={() => fileInput?.click()}
				/>
			{/if}
			{#if effectiveImage && canEdit}
				<Button
					type="button"
					variant="ghost"
					iconStart={Trash2}
					label={m.seo_banner_remove()}
					onclick={handleRemoveBanner}
				/>
			{/if}
		</div>
		<input
			type="url"
			bind:value={ogImageUrl}
			maxlength="2048"
			disabled={!canEdit}
			placeholder={m.seo_banner_url_placeholder()}
			class="h-8.5 rounded-sm bg-bg px-2.5 font-mono text-label text-text outline -outline-offset-1 outline-border-strong placeholder:text-text-3 focus:outline-accent disabled:opacity-60"
		/>
	</div>

	<div class="flex items-center justify-between gap-3">
		<span class="text-caption font-medium text-text-2">{m.seo_card_label()}</span>
		<Segmented
			surface="bg"
			label={m.seo_card_label()}
			value={twitterCard}
			options={[
				{ value: 'summary_large_image', label: m.seo_card_large() },
				{ value: 'summary', label: m.seo_card_summary() },
			]}
			onchange={(v) => {
				if (canEdit) twitterCard = v === 'summary' ? 'summary' : 'summary_large_image';
			}}
		/>
	</div>

	{#if onsave && canEdit}
		<div class="flex justify-end border-t border-border pt-3">
			<Button type="submit" label={saving ? m.seo_saving() : m.seo_save()} loading={saving} />
		</div>
	{/if}
</form>
