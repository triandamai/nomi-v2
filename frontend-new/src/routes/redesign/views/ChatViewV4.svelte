<script lang="ts">
	import { tick } from 'svelte';
	import {
		ArrowUp,
		ArrowUpRight,
		ChevronLeft,
		Copy,
		CornerDownRight,
		Download,
		Layers,
		Paperclip,
		Share2,
		Square,
		ThumbsDown,
		ThumbsUp,
		X,
	} from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import type { NomiRedesignStore } from '../store.svelte';
	import ThinkingTimeline from '../components/ThinkingTimeline.svelte';
	import ModelPicker from '../components/ModelPicker.svelte';

	type Props = { store: NomiRedesignStore };
	let { store }: Props = $props();

	let draft = $state('');
	let targetAgent = $state<CrewId>('nomi');
	let attached = $state<string[]>([]);
	let previewTab = $state<Record<string, 'preview' | 'code'>>({});
	let scroller = $state<HTMLDivElement>();

	const chat = $derived(store.activeChat);
	const linkedApp = $derived(chat.linkedAppId ? store.apps.find((a) => a.id === chat.linkedAppId) : null);

	$effect(() => {
		targetAgent = chat.agent;
	});

	$effect(() => {
		const count = chat.messages.length;
		const busy = store.streaming;
		void count;
		void busy;
		if (!scroller) return;
		const el = scroller;
		void tick().then(() => {
			const smooth = !window.matchMedia('(prefers-reduced-motion: reduce)').matches;
			el.scrollTo({ top: el.scrollHeight, behavior: smooth ? 'smooth' : 'auto' });
		});
	});

	function send(text = draft) {
		const clean = text.trim();
		if (!clean || store.streaming) return;
		store.sendChatMessage(clean, targetAgent, attached);
		draft = '';
		attached = [];
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && !event.shiftKey) {
			event.preventDefault();
			send();
		}
	}

	function copyReply(text: string) {
		void navigator.clipboard?.writeText(text).catch(() => undefined);
		store.toast('Copied to clipboard', undefined, 'info');
	}
</script>

<div class="chat-layout">
	<header class="chat-topbar">
		<div class="chat-head-left">
			<button type="button" class="m-back-btn" aria-label="Back to Crew" onclick={() => store.openCrewList()}>
				<Icon icon={ChevronLeft} size={18} />
			</button>
			<Mascot agent={chat.agent} size={32} live mood={store.streaming ? 'thinking' : 'idle'} />
			<div class="chat-head-copy">
				<div class="chat-title-row">
					<h1 class="chat-title">{chat.title}</h1>
					<span class="chat-role-pill">{chat.roleTag}</span>
				</div>
				<span class="chat-sub">{store.currentModelLabel} · {store.selectedThinking} thinking</span>
			</div>
		</div>

		<div class="chat-head-actions">
			{#if linkedApp}
				<button type="button" class="open-app-pill" onclick={() => store.openApp(linkedApp.id)}>
					<Icon icon={Layers} size={13} />
					<span class="desk-label">Open {linkedApp.name}</span>
					<span class="m-label">App</span>
					<Icon icon={ArrowUpRight} size={12} />
				</button>
			{/if}
			<button
				type="button"
				class="head-btn"
				aria-label="Share chat"
				onclick={() => store.toast('Share link copied', 'Read-only link ready to paste', 'info')}
			>
				<Icon icon={Share2} size={14} />
				<span class="desk-label">Share</span>
			</button>
			<button
				type="button"
				class="head-btn desk-only-btn"
				aria-label="Export Markdown"
				onclick={() => store.toast('Exported Markdown', `${chat.title}.md downloaded`, 'info')}
			>
				<Icon icon={Download} size={14} />
			</button>
		</div>
	</header>

	<div bind:this={scroller} class="thread-scroll" data-nv-scroll>
		<div class="thread-col">
			{#each chat.messages as msg (msg.id)}
				{#if msg.sender === 'user'}
					<div class="user-turn">
						<div class="user-bubble">
							{#if msg.files?.length}
								<div class="msg-files">
									{#each msg.files as file (file)}
										<span class="msg-file-pill">
											<Icon icon={Paperclip} size={12} />
											<span>{file}</span>
										</span>
									{/each}
								</div>
							{/if}
							<p class="msg-text">{msg.text}</p>
						</div>
						<span class="turn-time">{msg.time}</span>
					</div>
				{:else}
					{@const agentId = msg.agent ?? 'nomi'}
					{@const agentInfo = store.crew.find((c) => c.id === agentId)}
					<article class="crew-turn">
						<div class="crew-head">
							<Mascot agent={agentId} size={20} live={false} />
							<span class="crew-speaker">{agentInfo?.name ?? 'Nomi'}</span>
							{#if agentInfo}
								<span class="crew-role">{agentInfo.role}</span>
							{/if}
							{#if msg.elapsed}
								<span class="crew-time">Worked for {msg.elapsed}</span>
							{/if}
						</div>

						{#if msg.activities?.length}
							<ThinkingTimeline elapsed={msg.elapsed} steps={msg.activities} defaultOpen={msg.id === 'mk-3' || msg.id === 'md-2'} />
						{/if}

						<p class="crew-prose">{msg.text}</p>

						{#if msg.blocks?.length}
							<div class="block-stack">
								{#each msg.blocks as block, idx (idx)}
									{#if block.kind === 'table'}
										<div class="data-card">
											<div class="data-card-head">{block.title}</div>
											<div class="table-wrap" tabindex="0" role="region" aria-label="{block.title} table">
												<table class="data-table">
													<thead>
														<tr>
															{#each block.columns as col (col)}
																<th>{col}</th>
															{/each}
														</tr>
													</thead>
													<tbody>
														{#each block.rows as row, rIdx (rIdx)}
															<tr>
																{#each row as cell, cIdx (cIdx)}
																	<td>{cell}</td>
																{/each}
															</tr>
														{/each}
													</tbody>
												</table>
											</div>
										</div>
									{:else if block.kind === 'preview'}
										{@const tabKey = `${msg.id}-${idx}`}
										{@const mode = previewTab[tabKey] ?? 'preview'}
										<div class="preview-card">
											<div class="preview-card-head">
												<span class="preview-card-title">{block.title}</span>
												<div class="preview-card-tabs">
													<button
														type="button"
														data-active={mode === 'preview'}
														onclick={() => (previewTab = { ...previewTab, [tabKey]: 'preview' })}
													>
														Preview
													</button>
													<button
														type="button"
														data-active={mode === 'code'}
														onclick={() => (previewTab = { ...previewTab, [tabKey]: 'code' })}
													>
														Code
													</button>
													<button type="button" onclick={() => copyReply(block.code)}>Copy</button>
													{#if block.appId}
														<button type="button" onclick={() => store.openApp(block.appId!)}>Expand</button>
													{/if}
												</div>
											</div>
											{#if mode === 'preview'}
												<div class="preview-live-banner" data-nv-aura-backdrop>
													<span class="plb-badge">{block.badge}</span>
													<h3>{block.headline}</h3>
													<p>{block.subline}</p>
													<button
														type="button"
														class="plb-cta"
														onclick={() => block.appId && store.openApp(block.appId)}
													>
														{block.cta}
													</button>
												</div>
											{:else}
												<pre class="preview-code">{block.code}</pre>
											{/if}
										</div>
									{:else if block.kind === 'project'}
										<div class="project-launch">
											<div class="launch-left">
												<Mascot agent="koda" size={20} live={false} />
												<div class="launch-copy">
													<span class="launch-name">{block.name}</span>
													<span class="launch-meta">{block.status} · {block.url}</span>
												</div>
											</div>
											<button type="button" class="launch-btn" onclick={() => store.openApp(block.appId)}>
												<span>Open workspace</span>
												<Icon icon={ArrowUpRight} size={13} />
											</button>
										</div>
									{/if}
								{/each}
							</div>
						{/if}

						<div class="reply-bar">
							<button type="button" class="mini-icon" aria-label="Copy" onclick={() => copyReply(msg.text)}>
								<Icon icon={Copy} size={13} />
							</button>
							<button
								type="button"
								class="mini-icon"
								data-active={msg.feedback === 'up'}
								aria-label="Helpful"
								onclick={() => (msg.feedback = msg.feedback === 'up' ? null : 'up')}
							>
								<Icon icon={ThumbsUp} size={13} />
							</button>
							<button
								type="button"
								class="mini-icon"
								data-active={msg.feedback === 'down'}
								aria-label="Not helpful"
								onclick={() => (msg.feedback = msg.feedback === 'down' ? null : 'down')}
							>
								<Icon icon={ThumbsDown} size={13} />
							</button>
						</div>

						{#if msg.followUps?.length}
							<div class="followups">
								{#each msg.followUps as next (next)}
									<button type="button" class="followup-btn" onclick={() => send(next)}>
										<Icon icon={CornerDownRight} size={13} />
										<span>{next}</span>
									</button>
								{/each}
							</div>
						{/if}
					</article>
				{/if}
			{/each}

			{#if store.streaming}
				<article class="crew-turn">
					<div class="crew-head">
						<Mascot agent={store.streamingAgent} size={20} live mood="thinking" />
						<span class="crew-speaker">{store.crew.find((c) => c.id === store.streamingAgent)?.name ?? 'Nomi'}</span>
					</div>
					<ThinkingTimeline
						working
						defaultOpen
						steps={[
							{ tool: 'Reading workspace context', target: 'Warung Kopi Bu Siti', kind: 'read' },
							{ tool: 'Drafting response…', kind: 'think' },
						]}
					/>
				</article>
			{/if}
		</div>
	</div>

	<div class="composer-dock">
		<div class="dock-inner">
			<div data-nv-composer data-active={store.streaming}>
				<div class="dock-box" data-nv-composer-inner>
					{#if attached.length > 0}
						<div class="dock-files">
							{#each attached as file (file)}
								<span class="msg-file-pill">
									<Icon icon={Paperclip} size={12} />
									<span>{file}</span>
									<button type="button" aria-label="Remove {file}" onclick={() => (attached = attached.filter((f) => f !== file))}>
										<Icon icon={X} size={12} />
									</button>
								</span>
							{/each}
						</div>
					{/if}

					<textarea
						bind:value={draft}
						rows="1"
						{onkeydown}
						placeholder="Message {chat.title}…"
						aria-label="Message {chat.title}"
						class="dock-input"
					></textarea>

					<div class="dock-foot">
						<div class="dock-left">
							<button
								type="button"
								class="dock-tool"
								onclick={() => {
									if (!attached.includes('struk-kasir.png')) attached = [...attached, 'struk-kasir.png'];
								}}
							>
								<Icon icon={Paperclip} size={14} />
							</button>

							<div class="crew-inline">
								{#each store.crew.slice(0, 5) as member (member.id)}
									<button
										type="button"
										class="crew-dot-btn"
										data-active={targetAgent === member.id}
										onclick={() => (targetAgent = member.id)}
									>
										<Mascot agent={member.id} size={16} live={false} />
										<span>{member.name}</span>
									</button>
								{/each}
							</div>
						</div>

						<div class="dock-right">
							<ModelPicker {store} align="end" />
							{#if store.streaming}
								<button type="button" class="dock-send" aria-label="Stop" onclick={() => (store.streaming = false)}>
									<Icon icon={Square} size={12} />
								</button>
							{:else}
								<button type="button" class="dock-send" disabled={!draft.trim()} aria-label="Send" onclick={() => send()}>
									<Icon icon={ArrowUp} size={15} />
								</button>
							{/if}
						</div>
					</div>
				</div>
			</div>
		</div>
	</div>
</div>

<style>
	.chat-layout {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
	}

	.chat-topbar {
		position: sticky;
		top: 0;
		z-index: 20;
		display: flex;
		height: var(--nv-topbar-h);
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 0 20px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-bg) 88%, transparent);
		backdrop-filter: blur(12px);
	}

	.chat-title-row {
		display: flex;
		align-items: center;
		gap: 7px;
	}

	.chat-role-pill {
		padding: 1px 7px;
		border-radius: 6px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-weight: 500;
	}

	.chat-head-left {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 10px;
	}

	.chat-head-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
	}

	.chat-title {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 14px;
		font-weight: 600;
	}

	.chat-sub {
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.chat-head-actions {
		display: flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
	}

	.open-app-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 30px;
		padding: 0 11px;
		border-radius: 999px;
		border: 1px solid var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 12px;
		font-weight: 600;
		cursor: pointer;
	}

	.head-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 30px;
		padding: 0 10px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		cursor: pointer;
	}

	.head-btn:hover {
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
	}

	.thread-scroll {
		min-height: 0;
		flex: 1;
		overflow-y: auto;
		padding: 28px 24px 20px;
	}

	.thread-col {
		display: flex;
		width: 100%;
		max-width: 720px;
		margin: 0 auto;
		flex-direction: column;
		gap: 26px;
	}

	.user-turn {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 5px;
	}

	.user-bubble {
		display: flex;
		max-width: 560px;
		flex-direction: column;
		gap: 8px;
		padding: 12px 15px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.msg-files,
	.dock-files {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.msg-file-pill {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 3px 8px;
		border-radius: 7px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-size: 12px;
	}

	.msg-file-pill button {
		display: inline-flex;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		padding: 0;
	}

	.msg-text {
		margin: 0;
		font-size: 14.5px;
		line-height: 1.55;
		color: var(--nv-text);
	}

	.turn-time {
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.crew-turn {
		display: flex;
		flex-direction: column;
		gap: 11px;
	}

	.crew-head {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.crew-speaker {
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.crew-role {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.crew-time {
		margin-inline-start: auto;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.crew-prose {
		margin: 0;
		max-width: 65ch;
		font-size: 15px;
		line-height: 1.65;
		color: var(--nv-text);
		text-wrap: pretty;
	}

	.block-stack {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.data-card {
		overflow: hidden;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.data-card-head {
		padding: 10px 14px;
		border-bottom: 1px solid var(--nv-border);
		font-size: 12.5px;
		font-weight: 600;
		color: var(--nv-text-2);
	}

	.table-wrap {
		overflow-x: auto;
	}

	.data-table {
		width: 100%;
		border-collapse: collapse;
		font-size: 13px;
		font-variant-numeric: tabular-nums;
	}

	.data-table th,
	.data-table td {
		padding: 9px 14px;
		text-align: start;
		border-bottom: 1px solid var(--nv-border);
	}

	.data-table th {
		font-size: 11.5px;
		font-weight: 500;
		color: var(--nv-text-3);
	}

	.data-table tr:last-child td {
		border-bottom: 0;
	}

	.preview-card {
		overflow: hidden;
		border-radius: 13px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
	}

	.preview-card-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.preview-card-title {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.preview-card-tabs {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.preview-card-tabs button {
		height: 24px;
		padding: 0 8px;
		border-radius: 6px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 11.5px;
		cursor: pointer;
	}

	.preview-card-tabs button[data-active='true'],
	.preview-card-tabs button:hover {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.preview-live-banner {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
		padding: 22px 24px;
	}

	.plb-badge {
		font-size: 10.5px;
		font-weight: 700;
		letter-spacing: 0.06em;
		color: var(--nv-text-2);
	}

	.preview-live-banner h3 {
		margin: 0;
		font-size: 20px;
		font-weight: 700;
		letter-spacing: -0.02em;
	}

	.preview-live-banner p {
		margin: 0;
		font-size: 13.5px;
		color: var(--nv-text-2);
	}

	.plb-cta {
		margin-top: 6px;
		height: 34px;
		padding: 0 14px;
		border-radius: 999px;
		border: 0;
		background: var(--nv-text);
		color: var(--nv-bg);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
	}

	.preview-code {
		margin: 0;
		padding: 14px 16px;
		overflow-x: auto;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12px;
		line-height: 1.65;
		color: var(--nv-text-2);
	}

	.project-launch {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 13px 15px;
		border-radius: 12px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-card);
	}

	.launch-left {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 10px;
	}

	.launch-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
	}

	.launch-name {
		font-size: 13.5px;
		font-weight: 600;
	}

	.launch-meta {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.launch-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 32px;
		padding: 0 12px;
		border-radius: 9px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
		flex-shrink: 0;
	}

	.reply-bar {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.mini-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.mini-icon:hover,
	.mini-icon[data-active='true'] {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.followups {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding-top: 2px;
	}

	.followup-btn {
		display: inline-flex;
		width: fit-content;
		align-items: center;
		gap: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13px;
		cursor: pointer;
		padding: 3px 0;
	}

	.followup-btn:hover {
		color: var(--nv-text);
	}

	.composer-dock {
		flex-shrink: 0;
		padding: 10px 24px 18px;
	}

	.dock-inner {
		width: 100%;
		max-width: 720px;
		margin: 0 auto;
	}

	.dock-box {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 11px 13px;
	}

	.dock-input {
		width: 100%;
		resize: none;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14.5px;
		line-height: 1.5;
		outline: none;
	}

	.dock-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.dock-left {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 6px;
		overflow-x: auto;
	}

	.dock-right {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 6px;
	}

	.dock-tool {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		border-radius: 8px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		flex-shrink: 0;
	}

	.dock-tool:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.crew-inline {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.crew-dot-btn {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 26px;
		padding: 0 8px;
		border-radius: 999px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12px;
		cursor: pointer;
		flex-shrink: 0;
	}

	.crew-dot-btn:hover {
		color: var(--nv-text);
		background: var(--nv-surface-hover);
	}

	.crew-dot-btn[data-active='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
	}

	.dock-send {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border-radius: 9px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		cursor: pointer;
		flex-shrink: 0;
	}

	.dock-send:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	.m-back-btn,
	.m-label {
		display: none;
	}

	@media (max-width: 768px) {
		.m-back-btn {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			width: 40px;
			height: 40px;
			margin-inline-start: -6px;
			border-radius: 10px;
			border: 0;
			background: transparent;
			color: var(--nv-text-2);
			cursor: pointer;
			flex-shrink: 0;
		}

		.mini-icon {
			width: 36px;
			height: 36px;
		}

		.dock-tool,
		.dock-send {
			width: 38px;
			height: 38px;
		}

		.crew-dot-btn {
			min-height: 32px;
		}

		.desk-label,
		.desk-only-btn {
			display: none;
		}

		.m-label {
			display: inline;
		}

		.chat-topbar {
			padding: 0 12px;
			gap: 8px;
		}

		.chat-head-left {
			gap: 8px;
		}

		.chat-sub {
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
		}

		.thread-scroll {
			padding: 16px 14px 20px;
		}

		.user-bubble {
			max-width: 88%;
		}

		.preview-card-head {
			flex-wrap: wrap;
			gap: 6px;
		}

		.project-launch {
			flex-wrap: wrap;
			gap: 10px;
		}

		.launch-btn {
			width: 100%;
			justify-content: center;
		}

		.composer-dock {
			padding: 8px 12px max(10px, env(safe-area-inset-bottom, 0px));
		}

		.dock-input {
			font-size: 16px;
		}

		.dock-foot {
			flex-wrap: wrap;
			gap: 6px;
		}

		.dock-left {
			width: 100%;
			scrollbar-width: none;
		}

		.dock-right {
			width: 100%;
			justify-content: space-between;
		}
	}
</style>
