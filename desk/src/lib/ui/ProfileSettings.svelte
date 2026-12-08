<script lang="ts">
	import { invalidateAll } from '$app/navigation';
	import { page } from '$app/state';
	import { ImageUp, Trash2 } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import type { Member, User } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { api, FieldErrors, toast } from '$lib/ui/client.svelte';

	let { user }: { user: User } = $props();

	const me = $derived((page.data.ws?.members as Member[] | undefined)?.find((m) => m.id === user.memberId) ?? null);
	const avatarUrl = $derived(me?.avatarUrl ?? null);

	let name = $state('');
	let nameError = $state('');
	let avatarError = $state('');
	let savingName = $state(false);
	let uploading = $state(false);
	let fileInput: HTMLInputElement | undefined = $state();

	$effect.pre(() => {
		name = user.name;
	});

	const dirty = $derived(name.trim() !== user.name);

	async function saveName(e: SubmitEvent) {
		e.preventDefault();
		if (!dirty || savingName) return;
		savingName = true;
		nameError = '';
		try {
			await api('PATCH', '/api/profile', { name: name.trim() }, 'Name updated.');
		} catch (err) {
			if (err instanceof FieldErrors) nameError = err.errors.name ?? err.message;
		} finally {
			savingName = false;
		}
	}

	async function squareWebp(file: File): Promise<Blob> {
		const bitmap = await createImageBitmap(file);
		try {
			const side = Math.min(bitmap.width, bitmap.height);
			const sx = (bitmap.width - side) / 2;
			const sy = (bitmap.height - side) / 2;
			const canvas = document.createElement('canvas');
			canvas.width = canvas.height = 256;
			const ctx = canvas.getContext('2d');
			if (!ctx) throw new Error('canvas');
			ctx.imageSmoothingQuality = 'high';
			ctx.drawImage(bitmap, sx, sy, side, side, 0, 0, 256, 256);
			const blob = await new Promise<Blob | null>((r) => canvas.toBlob(r, 'image/webp', 0.88));
			if (blob?.type === 'image/webp') return blob;
			const jpeg = await new Promise<Blob | null>((r) => canvas.toBlob(r, 'image/jpeg', 0.88));
			if (!jpeg) throw new Error('encode');
			return jpeg;
		} finally {
			bitmap.close();
		}
	}

	async function onPick(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (!file) return;
		avatarError = '';
		if (!file.type.startsWith('image/')) {
			avatarError = 'Pick a PNG, JPEG, WebP or GIF image.';
			return;
		}
		uploading = true;
		try {
			let blob: Blob;
			try {
				blob = await squareWebp(file);
			} catch {
				avatarError = 'This image couldn’t be read. Try a PNG or JPEG.';
				return;
			}
			let res: Response;
			try {
				res = await fetch('/api/profile/avatar', { method: 'PUT', headers: { 'content-type': blob.type }, body: blob });
			} catch {
				avatarError = 'You seem to be offline. Nothing was saved.';
				return;
			}
			const json = await res.json().catch(() => ({}));
			if (!res.ok) {
				avatarError = json.errors?.avatar ?? json.message ?? 'Couldn’t save the picture. Try again.';
				return;
			}
			await invalidateAll();
			toast('Profile picture updated.');
		} finally {
			uploading = false;
		}
	}

	async function removeAvatar() {
		avatarError = '';
		try {
			await api('DELETE', '/api/profile/avatar', undefined, 'Profile picture removed.');
		} catch {
			avatarError = 'Couldn’t remove the picture. Try again.';
		}
	}
</script>

<section class="rounded-md border border-border bg-surface p-5">
	<h2 class="text-ui font-semibold">Profile</h2>
	<p class="mt-0.5 text-caption text-text-3">Your name and picture show on the board, in chat and on every card you own.</p>

	{#if user.memberId}
		<div class="mt-4 flex flex-wrap items-center gap-4">
			<Person name={user.name} src={avatarUrl} size="lg" hideName />
			<div class="flex flex-col gap-2">
				<div class="flex flex-wrap gap-2">
					<Button variant="secondary" iconStart={ImageUp} label={avatarUrl ? 'Change picture' : 'Upload picture'} loading={uploading} disabled={uploading} onclick={() => fileInput?.click()} />
					{#if avatarUrl}
						<Button variant="ghost-danger" iconStart={Trash2} label="Remove" disabled={uploading} onclick={removeAvatar} />
					{/if}
				</div>
				<p class="text-caption text-text-3">Square crop, 256 × 256. PNG, JPEG, WebP or GIF.</p>
			</div>
			<input bind:this={fileInput} type="file" accept="image/png,image/jpeg,image/webp,image/gif" class="sr-only" tabindex="-1" aria-label="Profile picture file" onchange={onPick} />
		</div>
		{#if avatarError}<p role="alert" class="mt-2 text-caption text-danger">{avatarError}</p>{/if}
	{/if}

	<form class="mt-5 flex flex-col gap-1" onsubmit={saveName}>
		<label for="profile-name" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Display name</label>
		<div class="flex flex-wrap gap-2">
			<input
				id="profile-name"
				bind:value={name}
				maxlength="60"
				autocomplete="name"
				aria-invalid={nameError ? 'true' : undefined}
				aria-describedby={nameError ? 'profile-name-error' : undefined}
				class="h-9 min-w-0 flex-1 rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent aria-invalid:border-danger"
			/>
			<Button type="submit" variant="primary" label="Save name" loading={savingName} disabled={!dirty || savingName} />
		</div>
		{#if nameError}<p id="profile-name-error" class="text-caption text-danger">{nameError}</p>{/if}
	</form>

	<dl class="mt-5 grid grid-cols-[120px_minmax(0,1fr)] gap-y-2 border-t border-border pt-4 text-caption">
		<dt class="text-text-3">Email</dt>
		<dd class="font-mono text-text-2">{user.email}</dd>
		<dt class="text-text-3">Role</dt>
		<dd class="text-text-2">{user.role}{user.isFounder ? ' · Founder' : ''}</dd>
		<dt class="text-text-3">Wiki editing</dt>
		<dd class="text-text-2">{user.canEditWiki ? 'Enabled' : 'Read-only'}</dd>
	</dl>
</section>
