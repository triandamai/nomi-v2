<script lang="ts">
	import {
		AtSign,
		Bold,
		Code,
		FileSpreadsheet,
		FileText,
		Hash,
		Image as ImageIcon,
		Italic,
		Link2,
		List,
		Paperclip,
		Plus,
		Presentation,
		Quote,
		SendHorizontal,
		Smile,
		Strikethrough,
		X,
	} from '@lucide/svelte';
	import { QUICK_REACTIONS } from '$lib/domain/chat';
	import type { ChatChannelSummary, FileKind, GoogleConnectionInfo, Issue, Member } from '$lib/domain/types';
	import { toast } from '$lib/ui/client.svelte';
	import FileKindIcon from '$lib/ui/pm/FileKindIcon.svelte';
	import { notifyTyping } from './chat.svelte';
	import { compressChatImage, formatBytes } from './image-compress';

	type PendingImage = {
		id: string;
		rawFile: File;
		compressedFile: File;
		previewUrl: string;
		width: number;
		height: number;
		originalBytes: number;
		compressedBytes: number;
		savedPct: number;
		hd: boolean;
		recompressing: boolean;
	};

	type PendingFile = {
		id: string;
		title: string;
		url: string;
		mimeType: string;
		fileKind: FileKind;
		sizeBytes: number | null;
		driveFileId: string | null;
		projectFileId: number | null;
	};

	let {
		channelId,
		channelLabel,
		parentId = null,
		members,
		channels,
		issues,
		google,
		onSent,
	}: {
		channelId: number;
		channelLabel: string;
		parentId?: number | null;
		members: Member[];
		channels: ChatChannelSummary[];
		issues: Issue[];
		google: GoogleConnectionInfo;
		onSent?: () => void;
	} = $props();

	const draftKey = $derived(`nomi-chat-draft:${channelId}:${parentId ?? 0}`);

	let body = $state('');
	let alsoSend = $state(false);
	let showFormat = $state(true);
	let attachMenuOpen = $state(false);
	let emojiMenuOpen = $state(false);
	let linkModalOpen = $state(false);
	let linkUrl = $state('');
	let linkTitle = $state('');
	let sending = $state(false);
	let uploadingDrive = $state(false);
	let dragActive = $state(false);
	let pendingImages = $state<PendingImage[]>([]);
	let pendingFiles = $state<PendingFile[]>([]);
	let textareaEl = $state<HTMLTextAreaElement | null>(null);
	let imageInputEl = $state<HTMLInputElement | null>(null);
	let driveInputEl = $state<HTMLInputElement | null>(null);

	// Restore per-channel draft when switching channel/thread
	$effect(() => {
		const k = draftKey;
		try {
			body = localStorage.getItem(k) ?? '';
		} catch {
			body = '';
		}
		alsoSend = false;
	});

	function persistDraft(val: string) {
		try {
			if (val.trim()) localStorage.setItem(draftKey, val);
			else localStorage.removeItem(draftKey);
		} catch {}
	}

	// Smart @mention / #channel / KAN- issue autocomplete
	type Suggestion = { kind: 'mention' | 'channel' | 'issue'; label: string; sub?: string; insert: string };

	const activeTrigger = $derived.by(() => {
		const caret = textareaEl?.selectionStart ?? body.length;
		const before = body.slice(0, caret);
		const mMention = before.match(/(?:^|\s)@([A-Za-z0-9_.-]{0,24})$/);
		if (mMention) return { kind: 'mention' as const, query: mMention[1].toLowerCase(), start: before.length - mMention[1].length - 1, end: caret };
		const mChan = before.match(/(?:^|\s)#([a-z0-9-]{0,30})$/i);
		if (mChan) return { kind: 'channel' as const, query: mChan[1].toLowerCase(), start: before.length - mChan[1].length - 1, end: caret };
		const mIssue = before.match(/(?:^|\s)([A-Z]{2,6}-\d{0,4})$/);
		if (mIssue) return { kind: 'issue' as const, query: mIssue[1].toUpperCase(), start: before.length - mIssue[1].length, end: caret };
		return null;
	});

	const suggestions = $derived.by((): Suggestion[] => {
		const trig = activeTrigger;
		if (!trig) return [];
		if (trig.kind === 'mention') {
			const list: Suggestion[] = [];
			if ('nomi'.includes(trig.query)) {
				list.push({ kind: 'mention', label: '@nomi', sub: 'AI teammate — summarize, tasks, Wiki & Brain', insert: '@nomi ' });
			}
			list.push(
				...members
					.filter((m) => m.active && m.name.toLowerCase().includes(trig.query))
					.slice(0, 6)
					.map((m) => ({ kind: 'mention' as const, label: `@${m.name}`, sub: m.isFounder ? 'Founder' : 'Member', insert: `@${m.name.split(/\s+/)[0]} ` })),
			);
			if ('channel'.includes(trig.query)) {
				list.push({ kind: 'mention', label: '@channel', sub: 'Notify everyone in channel', insert: '@channel ' });
			}
			return list;
		}
		if (trig.kind === 'channel') {
			return channels
				.filter((c) => (c.kind === 'public' || c.kind === 'private') && c.name.toLowerCase().includes(trig.query))
				.slice(0, 6)
				.map((c) => ({ kind: 'channel', label: `#${c.name}`, sub: c.topic || undefined, insert: `#${c.name} ` }));
		}
		return issues
			.filter((i) => !i.archived && i.key.toUpperCase().startsWith(trig.query))
			.slice(0, 6)
			.map((i) => ({ kind: 'issue', label: i.key, sub: i.title, insert: `${i.key} ` }));
	});

	function applySuggestion(s: Suggestion) {
		const trig = activeTrigger;
		if (!trig) return;
		body = body.slice(0, trig.start) + s.insert + body.slice(trig.end);
		persistDraft(body);
		requestAnimationFrame(() => {
			if (!textareaEl) return;
			const pos = trig.start + s.insert.length;
			textareaEl.focus();
			textareaEl.setSelectionRange(pos, pos);
		});
	}

	function wrapFormat(before: string, after = before, placeholder = 'text') {
		const el = textareaEl;
		if (!el) {
			body += `${before}${placeholder}${after}`;
			return;
		}
		const start = el.selectionStart;
		const end = el.selectionEnd;
		const selected = body.slice(start, end) || placeholder;
		body = body.slice(0, start) + before + selected + after + body.slice(end);
		persistDraft(body);
		requestAnimationFrame(() => {
			el.focus();
			el.setSelectionRange(start + before.length, start + before.length + selected.length);
		});
	}

	async function addImages(files: FileList | File[]) {
		for (const f of Array.from(files)) {
			if (!f.type.startsWith('image/')) continue;
			try {
				const res = await compressChatImage(f, { hd: false });
				pendingImages = [
					...pendingImages,
					{
						id: crypto.randomUUID(),
						rawFile: f,
						compressedFile: res.file,
						previewUrl: res.previewUrl,
						width: res.width,
						height: res.height,
						originalBytes: res.originalBytes,
						compressedBytes: res.compressedBytes,
						savedPct: res.savedPct,
						hd: false,
						recompressing: false,
					},
				];
			} catch {
				toast(`Could not compress ${f.name}`);
			}
		}
	}

	async function toggleHd(id: string) {
		const cur = pendingImages.find((p) => p.id === id);
		if (!cur || cur.recompressing) return;
		const nextHd = !cur.hd;
		pendingImages = pendingImages.map((p) => (p.id === id ? { ...p, recompressing: true } : p));
		try {
			const res = await compressChatImage(cur.rawFile, { hd: nextHd });
			URL.revokeObjectURL(cur.previewUrl);
			pendingImages = pendingImages.map((p) =>
				p.id === id
					? {
							...p,
							compressedFile: res.file,
							previewUrl: res.previewUrl,
							width: res.width,
							height: res.height,
							compressedBytes: res.compressedBytes,
							savedPct: res.savedPct,
							hd: nextHd,
							recompressing: false,
						}
					: p,
			);
		} catch {
			pendingImages = pendingImages.map((p) => (p.id === id ? { ...p, recompressing: false } : p));
		}
	}

	function removePendingImage(id: string) {
		const cur = pendingImages.find((p) => p.id === id);
		if (cur) URL.revokeObjectURL(cur.previewUrl);
		pendingImages = pendingImages.filter((p) => p.id !== id);
	}

	async function uploadDriveFile(file: File) {
		if (!google.connected) {
			toast('Connect Google Drive in Settings to upload documents.');
			return;
		}
		uploadingDrive = true;
		attachMenuOpen = false;
		try {
			const form = new FormData();
			form.append('file', file);
			const res = await fetch(`/api/chat/channels/${channelId}/drive`, { method: 'POST', body: form });
			const json = (await res.json().catch(() => ({}))) as { attachment?: Omit<PendingFile, 'id'>; message?: string };
			if (!res.ok || !json.attachment) {
				toast(json.message ?? 'Google Drive upload failed.');
				return;
			}
			pendingFiles = [...pendingFiles, { id: crypto.randomUUID(), ...json.attachment }];
			toast(`Uploaded ${file.name} to Google Drive`);
		} finally {
			uploadingDrive = false;
		}
	}

	async function createDriveDoc(kind: 'gdoc' | 'gsheet' | 'gslide') {
		if (!google.connected) {
			toast('Connect Google Drive in Settings first.');
			return;
		}
		const label = kind === 'gsheet' ? 'Google Sheet' : kind === 'gslide' ? 'Google Slides deck' : 'Google Doc';
		const title = prompt(`Name for new ${label}:`);
		if (!title?.trim()) return;
		uploadingDrive = true;
		attachMenuOpen = false;
		try {
			const res = await fetch(`/api/chat/channels/${channelId}/drive`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ kind, title: title.trim() }),
			});
			const json = (await res.json().catch(() => ({}))) as { attachment?: Omit<PendingFile, 'id'>; message?: string };
			if (!res.ok || !json.attachment) {
				toast(json.message ?? `Could not create ${label}.`);
				return;
			}
			pendingFiles = [...pendingFiles, { id: crypto.randomUUID(), ...json.attachment }];
			toast(`Created ${title.trim()}`);
		} finally {
			uploadingDrive = false;
		}
	}

	function attachExternalLink() {
		const url = linkUrl.trim();
		if (!/^https?:\/\//i.test(url)) return toast('Enter a valid https:// URL.');
		const title = linkTitle.trim() || url.replace(/^https?:\/\//, '').slice(0, 64);
		pendingFiles = [
			...pendingFiles,
			{
				id: crypto.randomUUID(),
				title,
				url,
				mimeType: '',
				fileKind: url.includes('figma.com') ? 'figma' : url.includes('github.com') ? 'github' : 'link',
				sizeBytes: null,
				driveFileId: null,
				projectFileId: null,
			},
		];
		linkUrl = '';
		linkTitle = '';
		linkModalOpen = false;
	}

	function onPaste(e: ClipboardEvent) {
		const files = e.clipboardData?.files;
		if (!files?.length) return;
		const imgs = Array.from(files).filter((f) => f.type.startsWith('image/'));
		if (imgs.length) {
			e.preventDefault();
			void addImages(imgs);
		}
	}

	function onDrop(e: DragEvent) {
		e.preventDefault();
		dragActive = false;
		const files = e.dataTransfer?.files;
		if (!files?.length) return;
		const imgs: File[] = [];
		const others: File[] = [];
		for (const f of Array.from(files)) {
			if (f.type.startsWith('image/')) imgs.push(f);
			else others.push(f);
		}
		if (imgs.length) void addImages(imgs);
		for (const o of others) void uploadDriveFile(o);
	}

	async function send() {
		if (sending) return;
		if (!body.trim() && pendingImages.length === 0 && pendingFiles.length === 0) return;

		sending = true;
		try {
			const attachments: {
				mediaId?: number | null;
				projectFileId?: number | null;
				title: string;
				url: string;
				mimeType: string;
				fileKind: FileKind;
				sizeBytes: number | null;
				width?: number | null;
				height?: number | null;
				driveFileId?: string | null;
			}[] = [];

			// 1. Upload WhatsApp-style compressed images to /api/chat/media
			for (const img of pendingImages) {
				const fd = new FormData();
				fd.append('channelId', String(channelId));
				fd.append('file', img.compressedFile, img.compressedFile.name);
				fd.append('width', String(img.width));
				fd.append('height', String(img.height));
				fd.append('originalBytes', String(img.originalBytes));
				const upRes = await fetch('/api/chat/media', { method: 'POST', body: fd });
				const upJson = (await upRes.json().catch(() => ({}))) as {
					media?: { mediaId: number; url: string; mimeType: string; title: string; sizeBytes: number; width: number | null; height: number | null };
					message?: string;
				};
				if (!upRes.ok || !upJson.media) {
					toast(upJson.message ?? 'Image upload failed.');
					return;
				}
				attachments.push({
					mediaId: upJson.media.mediaId,
					title: upJson.media.title,
					url: upJson.media.url,
					mimeType: upJson.media.mimeType,
					fileKind: 'image',
					sizeBytes: upJson.media.sizeBytes,
					width: upJson.media.width,
					height: upJson.media.height,
				});
			}

			// 2. Append Google Drive / link attachments
			for (const pf of pendingFiles) {
				attachments.push({
					projectFileId: pf.projectFileId,
					title: pf.title,
					url: pf.url,
					mimeType: pf.mimeType,
					fileKind: pf.fileKind,
					sizeBytes: pf.sizeBytes,
					driveFileId: pf.driveFileId,
				});
			}

			const res = await fetch(`/api/chat/channels/${channelId}/messages`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					body: body.trim(),
					parentId,
					alsoSentToChannel: Boolean(parentId && alsoSend),
					attachments,
				}),
			});
			if (!res.ok) {
				const err = (await res.json().catch(() => ({}))) as { message?: string };
				toast(err.message ?? 'Could not send message.');
				return;
			}

			for (const img of pendingImages) URL.revokeObjectURL(img.previewUrl);
			pendingImages = [];
			pendingFiles = [];
			body = '';
			alsoSend = false;
			persistDraft('');
			onSent?.();
		} finally {
			sending = false;
		}
	}
</script>

<div
	role="region"
	aria-label="Message composer"
	ondragover={(e) => {
		e.preventDefault();
		dragActive = true;
	}}
	ondragleave={() => (dragActive = false)}
	ondrop={onDrop}
	class={[
		'relative rounded-md border bg-surface transition-colors',
		dragActive ? 'border-accent ring-2 ring-accent/30' : 'border-border-strong focus-within:border-accent',
	]}
>
	<!-- Autocomplete Popover (@mention, #channel, KAN- issue) -->
	{#if suggestions.length > 0}
		<div class="absolute inset-x-0 bottom-full z-30 mb-1.5 max-h-56 overflow-y-auto rounded-md border border-border-strong bg-surface p-1 shadow-float">
			{#each suggestions as s (s.label + (s.sub ?? ''))}
				<button
					type="button"
					onmousedown={(e) => {
						e.preventDefault();
						applySuggestion(s);
					}}
					class="flex w-full items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-caption hover:bg-surface-2"
				>
					<span class="font-medium text-text">{s.label}</span>
					{#if s.sub}
						<span class="min-w-0 flex-1 truncate text-label text-text-3">{s.sub}</span>
					{/if}
				</button>
			{/each}
		</div>
	{/if}

	<!-- Formatting Toolbar -->
	{#if showFormat}
		<div class="flex flex-wrap items-center gap-0.5 border-b border-border px-2 py-1 text-text-3">
			<button type="button" onclick={() => wrapFormat('**')} title="Bold" class="inline-flex size-6.5 items-center justify-center rounded-xs hover:bg-surface-2 hover:text-text"><Bold size={13} /></button>
			<button type="button" onclick={() => wrapFormat('*')} title="Italic" class="inline-flex size-6.5 items-center justify-center rounded-xs hover:bg-surface-2 hover:text-text"><Italic size={13} /></button>
			<button type="button" onclick={() => wrapFormat('~~')} title="Strikethrough" class="inline-flex size-6.5 items-center justify-center rounded-xs hover:bg-surface-2 hover:text-text"><Strikethrough size={13} /></button>
			<span class="mx-1 h-3.5 w-px bg-border"></span>
			<button type="button" onclick={() => wrapFormat('`')} title="Inline code" class="inline-flex size-6.5 items-center justify-center rounded-xs hover:bg-surface-2 hover:text-text"><Code size={13} /></button>
			<button type="button" onclick={() => wrapFormat('> ', '', 'quote')} title="Blockquote" class="inline-flex size-6.5 items-center justify-center rounded-xs hover:bg-surface-2 hover:text-text"><Quote size={13} /></button>
			<button type="button" onclick={() => wrapFormat('- ', '', 'item')} title="Bullet list" class="inline-flex size-6.5 items-center justify-center rounded-xs hover:bg-surface-2 hover:text-text"><List size={13} /></button>
			<button type="button" onclick={() => (linkModalOpen = !linkModalOpen)} title="Attach link" class="inline-flex size-6.5 items-center justify-center rounded-xs hover:bg-surface-2 hover:text-text"><Link2 size={13} /></button>
		</div>
	{/if}

	<!-- Pending Attachments Preview Strip -->
	{#if pendingImages.length > 0 || pendingFiles.length > 0}
		<div class="flex flex-wrap gap-2 border-b border-border px-3 py-2">
			{#each pendingImages as img (img.id)}
				<div class="relative flex items-center gap-2 rounded-sm border border-border bg-bg p-1.5 pr-2">
					<img src={img.previewUrl} alt={img.compressedFile.name} class="size-11 rounded-xs object-cover" />
					<div class="flex flex-col text-left">
						<span class="max-w-32 truncate text-caption font-medium text-text">{img.compressedFile.name}</span>
						<span class="font-mono text-[10px] text-text-3">
							{formatBytes(img.compressedBytes)}{#if img.savedPct > 5} · -{img.savedPct}%{/if}
						</span>
						<button
							type="button"
							disabled={img.recompressing}
							onclick={() => toggleHd(img.id)}
							title="Toggle WhatsApp-style HD (2400px) vs Standard (1600px)"
							class={[
								'mt-0.5 w-fit rounded-xs border px-1 py-0 font-mono text-[9px] font-semibold uppercase',
								img.hd ? 'border-accent bg-accent-bg/40 text-accent' : 'border-border text-text-3 hover:text-text',
							]}
						>
							{img.recompressing ? '…' : img.hd ? 'HD ON' : 'HD'}
						</button>
					</div>
					<button
						type="button"
						onclick={() => removePendingImage(img.id)}
						aria-label="Remove image"
						class="absolute -top-1.5 -right-1.5 inline-flex size-4.5 items-center justify-center rounded-full border border-border-strong bg-surface text-text-2 hover:text-text"
					>
						<X size={10} />
					</button>
				</div>
			{/each}

			{#each pendingFiles as pf (pf.id)}
				<div class="flex items-center gap-2 rounded-sm border border-border bg-bg px-2.5 py-1.5 text-caption">
					<FileKindIcon kind={pf.fileKind} size="sm" />
					<span class="max-w-40 truncate text-text">{pf.title}</span>
					<button type="button" onclick={() => (pendingFiles = pendingFiles.filter((x) => x.id !== pf.id))} class="text-text-3 hover:text-text" aria-label="Remove file">
						<X size={12} />
					</button>
				</div>
			{/each}
		</div>
	{/if}

	<!-- Quick Link Popover -->
	{#if linkModalOpen}
		<div class="flex flex-wrap items-center gap-2 border-b border-border bg-bg/70 px-3 py-2">
			<input bind:value={linkUrl} placeholder="https://figma.com/..." class="min-w-44 flex-1 rounded-xs border border-border bg-surface px-2 py-1 text-caption outline-none focus:border-accent" />
			<input bind:value={linkTitle} placeholder="Label (optional)" class="w-36 rounded-xs border border-border bg-surface px-2 py-1 text-caption outline-none focus:border-accent" />
			<button type="button" onclick={attachExternalLink} class="rounded-xs bg-accent px-2.5 py-1 text-caption font-medium text-accent-ink">Add</button>
			<button type="button" onclick={() => (linkModalOpen = false)} class="text-text-3 hover:text-text"><X size={13} /></button>
		</div>
	{/if}

	<!-- Textarea -->
	<textarea
		bind:this={textareaEl}
		bind:value={body}
		rows={parentId ? 2 : 2}
		placeholder={parentId ? 'Reply in thread… (mention @nomi for AI help)' : `Message ${channelLabel} — paste screenshots (⌘V), mention @nomi, @name, or KAN-44`}
		oninput={() => {
			persistDraft(body);
			notifyTyping(channelId, parentId);
		}}
		onpaste={onPaste}
		onkeydown={(e) => {
			if (e.key === 'Enter' && !e.shiftKey) {
				if (suggestions.length > 0 && e.key === 'Enter') {
					e.preventDefault();
					applySuggestion(suggestions[0]);
					return;
				}
				e.preventDefault();
				void send();
			}
		}}
		class="max-h-48 w-full resize-none bg-transparent px-3 py-2.5 text-ui text-text outline-none placeholder:text-text-3"
	></textarea>

	<!-- Hidden File Inputs -->
	<input
		bind:this={imageInputEl}
		type="file"
		accept="image/*"
		multiple
		class="hidden"
		onchange={(e) => {
			const files = (e.currentTarget as HTMLInputElement).files;
			if (files?.length) void addImages(files);
			e.currentTarget.value = '';
		}}
	/>
	<input
		bind:this={driveInputEl}
		type="file"
		class="hidden"
		onchange={(e) => {
			const file = (e.currentTarget as HTMLInputElement).files?.[0];
			if (file) void uploadDriveFile(file);
			e.currentTarget.value = '';
		}}
	/>

	<!-- Bottom Controls Bar -->
	<div class="flex items-center gap-1 px-2 pb-2">
		<!-- + Attach Popover -->
		<div class="relative">
			<button
				type="button"
				onclick={() => {
					attachMenuOpen = !attachMenuOpen;
					emojiMenuOpen = false;
				}}
				title="Attach image or Google Drive file"
				class="inline-flex size-7 items-center justify-center rounded-sm bg-surface-2 text-text-2 hover:text-text"
			>
				<Plus size={14} strokeWidth={2} />
			</button>
			{#if attachMenuOpen}
				<div class="absolute bottom-full left-0 z-30 mb-1.5 w-60 overflow-hidden rounded-md border border-border-strong bg-surface p-1 shadow-float">
					<button
						type="button"
						onclick={() => {
							attachMenuOpen = false;
							imageInputEl?.click();
						}}
						class="flex w-full items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-caption text-text hover:bg-surface-2"
					>
						<ImageIcon size={13} class="text-accent" />
						<span>Upload image <span class="text-label text-text-3">(compressed)</span></span>
					</button>
					<button
						type="button"
						onclick={() => {
							attachMenuOpen = false;
							driveInputEl?.click();
						}}
						class="flex w-full items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-caption text-text hover:bg-surface-2"
					>
						<Paperclip size={13} class="text-text-2" />
						<span>Upload file to Google Drive</span>
					</button>
					<div class="my-1 h-px bg-border"></div>
					<button type="button" onclick={() => createDriveDoc('gdoc')} class="flex w-full items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-caption text-text hover:bg-surface-2">
						<FileText size={13} class="text-crew-iris-ink" /> <span>New Google Doc</span>
					</button>
					<button type="button" onclick={() => createDriveDoc('gsheet')} class="flex w-full items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-caption text-text hover:bg-surface-2">
						<FileSpreadsheet size={13} class="text-accent" /> <span>New Google Sheet</span>
					</button>
					<button type="button" onclick={() => createDriveDoc('gslide')} class="flex w-full items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-caption text-text hover:bg-surface-2">
						<Presentation size={13} class="text-warning" /> <span>New Google Slides</span>
					</button>
					{#if !google.connected}
						<a href="/settings" class="mt-1 block rounded-sm bg-surface-2/70 px-2.5 py-1.5 text-label text-text-3 hover:text-text">
							Connect Google Drive in Settings →
						</a>
					{/if}
				</div>
			{/if}
		</div>

		<button
			type="button"
			onclick={() => (showFormat = !showFormat)}
			title="Toggle formatting toolbar"
			class={['inline-flex h-7 items-center justify-center rounded-sm px-2 text-caption font-medium', showFormat ? 'bg-surface-2 text-text' : 'text-text-3 hover:text-text']}
		>
			Aa
		</button>

		<button
			type="button"
			onclick={() => {
				body += '@';
				textareaEl?.focus();
			}}
			title="Mention teammate"
			class="inline-flex size-7 items-center justify-center rounded-sm text-text-3 hover:bg-surface-2 hover:text-text"
		>
			<AtSign size={14} />
		</button>

		<button
			type="button"
			onclick={() => {
				body += '#';
				textareaEl?.focus();
			}}
			title="Reference channel"
			class="inline-flex size-7 items-center justify-center rounded-sm text-text-3 hover:bg-surface-2 hover:text-text"
		>
			<Hash size={14} />
		</button>

		<div class="relative">
			<button
				type="button"
				onclick={() => {
					emojiMenuOpen = !emojiMenuOpen;
					attachMenuOpen = false;
				}}
				title="Insert emoji"
				class="inline-flex size-7 items-center justify-center rounded-sm text-text-3 hover:bg-surface-2 hover:text-text"
			>
				<Smile size={14} />
			</button>
			{#if emojiMenuOpen}
				<div class="absolute bottom-full left-0 z-30 mb-1.5 flex items-center gap-0.5 rounded-sm border border-border-strong bg-surface p-1 shadow-float">
					{#each QUICK_REACTIONS as e (e)}
						<button
							type="button"
							onclick={() => {
								body += e;
								emojiMenuOpen = false;
								textareaEl?.focus();
							}}
							class="inline-flex size-7 items-center justify-center rounded-xs hover:bg-surface-2"
						>
							{e}
						</button>
					{/each}
				</div>
			{/if}
		</div>

		{#if parentId}
			<label class="ml-2 flex cursor-pointer items-center gap-1.5 text-label text-text-3 select-none hover:text-text">
				<input type="checkbox" bind:checked={alsoSend} class="rounded-xs accent-accent" />
				<span>Also send to {channelLabel}</span>
			</label>
		{/if}

		<span class="flex-1"></span>

		{#if uploadingDrive}
			<span class="mr-2 font-mono text-label text-text-3">Uploading to Drive…</span>
		{/if}

		<button
			type="button"
			disabled={sending || (!body.trim() && pendingImages.length === 0 && pendingFiles.length === 0)}
			onclick={send}
			aria-label="Send message"
			class="inline-flex h-7 items-center gap-1 rounded-sm bg-accent px-2.5 text-caption font-medium text-accent-ink transition-opacity disabled:opacity-40"
		>
			<SendHorizontal size={13} />
		</button>
	</div>
</div>
