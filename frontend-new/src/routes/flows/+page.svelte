<script lang="ts">
	import '$lib/ui/scrim.css';
	import { browser, dev } from '$app/environment';
	import { tick } from 'svelte';
	import { page } from '$app/state';
	import {
		ArrowUpRight,
		ChevronDown,
		ChevronRight,
		KeyRound,
		LayoutGrid,
		PanelLeft,
		Plus,
		Search,
		X,
	} from '@lucide/svelte';
	import '$lib/ui/tokens.css';
	import catalog from 'virtual:nomi-flows';
	import { storyCaptureLoaders } from 'virtual:nomi-flow-captures';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Toast, { type ToastEntry } from '$lib/ui/primitives/Toast.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import CommandPalette, { type CommandItem } from '$lib/ui/shells/CommandPalette.svelte';
	import {
		addEdge,
		addFrame,
		applyViewportPreview,
		createStarterFlowForStory,
		deleteEdge,
		deleteFrame,
		importRawFlowIntoStory,
		moveFrame,
		parseNomiFlow,
		resizeFrame,
		resolveFrameCapturePath,
		routeToLivePath,
		updateEdge,
		updateFrame,
	} from '$lib/flows/document';
	import { buildStoryFlowPrompt, getStoryAuthSurface, matchesAuthFilter } from '$lib/flows/journey';
	import {
		VIEWPORT_PRESETS,
		type FlowDeployEntry,
		type FlowDomainMeta,
		type FlowEdge,
		type FlowEdgeSide,
		type FlowFrame,
		type FlowInspectElement,
		type FlowPlatform,
		type FlowStoryCapturesPayload,
		type FlowStoryRecord,
		type FlowTheme,
		type NomiFlowDocument,
	} from '$lib/flows/types';
	import DeploySwitcher from './DeploySwitcher.svelte';
	import DevSidebar from './DevSidebar.svelte';
	import FlowCanvas from './FlowCanvas.svelte';
	import FlowInspector from './FlowInspector.svelte';
	import OverviewGrid from './OverviewGrid.svelte';

	const canWriteDisk = dev && !__DS_STATIC__;
	const TOKEN_STORAGE_KEY = 'nomi-flows-gh-token';

	let stories = $state<FlowStoryRecord[]>(structuredClone(catalog.stories));
	let domains = $state<FlowDomainMeta[]>(structuredClone(catalog.domains));
	let deploys = $state<FlowDeployEntry[]>(structuredClone(catalog.deploys));
	let hostConfig = $state<{
		env: 'local' | 'staging' | 'production';
		appOrigin: string;
		landingOrigin: string;
		serverGitHubConfigured: boolean;
		canWrite: boolean;
	}>({
		env: catalog.currentEnv,
		appOrigin: canWriteDisk ? '' : catalog.currentEnv === 'production' ? 'https://app.nomi.build' : 'https://app-staging.nomi.build',
		landingOrigin: canWriteDisk ? '' : catalog.currentEnv === 'production' ? 'https://nomi.build' : 'https://staging.nomi.build',
		serverGitHubConfigured: false,
		canWrite: canWriteDisk,
	});
	let userGitHubToken = $state('');
	let githubDialogOpen = $state(false);
	let githubTokenInput = $state('');
	let pendingAction = $state<(() => void) | null>(null);
	let lastPr = $state<{ number: number | null; url: string; branch: string } | null>(null);

	const initParams = browser ? new URLSearchParams(window.location.search) : null;
	const initThemeParam = initParams?.get('theme');
	const initStoryParam = initParams?.get('story');
	const initFrameParam = initParams?.get('frame') ?? null;
	const initEditParam = initParams?.get('edit') === '1';

	let sidebarOpen = $state(true);
	let mobileDrawerOpen = $state(false);
	let sidebarMode = $state<'pages' | 'dev'>('pages');
	let sidebarAuthFilter = $state<'all' | 'public' | 'signed-in'>('all');
	let platform = $state<FlowPlatform>('web');
	let theme = $state<FlowTheme>(initThemeParam === 'light' || initThemeParam === 'dark' ? initThemeParam : 'dark');
	let switchingTheme = $state(false);
	let presetId = $state('flow-default');
	let selectedDeployId = $state(catalog.deploys[0]?.id ?? '');
	let activeStoryId = $state<string | null>(
		initStoryParam && initStoryParam !== 'overview' && catalog.stories.some((s) => s.id === initStoryParam)
			? initStoryParam
			: null,
	);
	let pendingFocusFrameId = $state<string | null>(initFrameParam);
	let editMode = $state(initEditParam);
	let inspectorOpen = $state(initEditParam);
	let selectedFrameId = $state<string | null>(initFrameParam);
	let selectedEdgeId = $state<string | null>(null);
	let selectedInspect = $state<{ frameId: string; elementId: string } | null>(null);
	let liveFrameIds = $state<string[]>([]);
	let paletteOpen = $state(false);
	let saving = $state(false);
	let toasts = $state<ToastEntry[]>([]);

	let createDialogOpen = $state(false);
	let creatingStory = $state(false);
	let newDomain = $state('AUTH');
	let newTitle = $state('');
	let newSlug = $state('');
	let newRoute = $state('/(app)');
	let newStoryError = $state('');

	let canvasRef = $state<FlowCanvas>();
	let docsByStory = $state<Record<string, NomiFlowDocument>>({});
	let capturesByStory = $state<Record<string, FlowStoryCapturesPayload>>({});
	let loadingCapturesFor = $state<string | null>(null);
	let dirtyByStory = $state<Record<string, boolean>>({});
	let undoByStory = $state<Record<string, NomiFlowDocument[]>>({});
	let redoByStory = $state<Record<string, NomiFlowDocument[]>>({});
	let collapsedDomains = $state<Record<string, boolean>>({});

	const canSaveAnywhere = $derived(canWriteDisk || hostConfig.canWrite || Boolean(userGitHubToken));
	const saveLabel = $derived(canWriteDisk ? 'Save flow' : canSaveAnywhere ? 'Save PR' : 'Connect & Save');

	function hostedHeaders(): Record<string, string> {
		const headers: Record<string, string> = { 'Content-Type': 'application/json' };
		if (userGitHubToken) headers['X-GitHub-Token'] = userGitHubToken;
		return headers;
	}

	async function syncHostedConfig(tokenOverride?: string) {
		if (!__DS_STATIC__ || !browser) return;
		const headers: Record<string, string> = {};
		const tok = tokenOverride ?? userGitHubToken;
		if (tok) headers['X-GitHub-Token'] = tok;
		try {
			const res = await fetch('/api/flows/config', { headers });
			if (res.ok) {
				const data = (await res.json()) as {
					env?: 'staging' | 'production';
					appOrigin?: string;
					landingOrigin?: string;
					serverGitHubConfigured?: boolean;
					canWrite?: boolean;
				};
				hostConfig = {
					env: data.env ?? catalog.currentEnv,
					appOrigin: data.appOrigin ?? hostConfig.appOrigin,
					landingOrigin: data.landingOrigin ?? hostConfig.landingOrigin,
					serverGitHubConfigured: !!data.serverGitHubConfigured,
					canWrite: !!data.canWrite,
				};
			}
		} catch {
			return;
		}
		try {
			const dRes = await fetch('/api/flows/deploys', { headers });
			if (dRes.ok) {
				const dData = (await dRes.json()) as { ok?: boolean; deploys?: FlowDeployEntry[] };
				if (dData.ok && Array.isArray(dData.deploys) && dData.deploys.length > 0) {
					deploys = dData.deploys;
					selectedDeployId = dData.deploys[0].id;
				}
			}
		} catch {
			return;
		}
	}

	$effect(() => {
		if (!browser || canWriteDisk) return;
		try {
			const saved = sessionStorage.getItem(TOKEN_STORAGE_KEY) ?? '';
			if (saved) userGitHubToken = saved;
		} catch {
			userGitHubToken = '';
		}
		void syncHostedConfig();
	});

	$effect(() => {
		if (!browser) return;
		const params = page.url.searchParams;
		const qStory = params.get('story');
		const qFrame = params.get('frame');
		const qTheme = params.get('theme');
		const qEdit = params.get('edit');
		if (qTheme === 'light' || qTheme === 'dark') theme = qTheme;
		if (qStory === 'overview') activeStoryId = null;
		else if (qStory && stories.some((s) => s.id === qStory)) activeStoryId = qStory;
		if (qFrame) {
			selectedFrameId = qFrame;
			pendingFocusFrameId = qFrame;
		}
		if (qEdit === '1') {
			editMode = true;
			inspectorOpen = true;
		}
	});

	async function ensureStoryCaptures(storyId: string): Promise<FlowStoryCapturesPayload> {
		if (capturesByStory[storyId]) return capturesByStory[storyId];
		const loader = storyCaptureLoaders[storyId];
		if (!loader) return { images: {}, inspect: {} };
		const mod = await loader();
		const payload = mod.default ?? { images: {}, inspect: {} };
		capturesByStory = { ...capturesByStory, [storyId]: payload };
		return payload;
	}

	$effect(() => {
		if (!browser || !activeStoryId) return;
		const storyId = activeStoryId;
		if (capturesByStory[storyId]) return;
		if (!storyCaptureLoaders[storyId]) return;
		let cancelled = false;
		loadingCapturesFor = storyId;
		const timer = setTimeout(() => {
			void ensureStoryCaptures(storyId).finally(() => {
				if (!cancelled && loadingCapturesFor === storyId) {
					loadingCapturesFor = null;
				}
			});
		}, 0);
		return () => {
			cancelled = true;
			clearTimeout(timer);
		};
	});

	const activeStory = $derived(activeStoryId ? stories.find((s) => s.id === activeStoryId) ?? null : null);
	const activePayload = $derived<FlowStoryCapturesPayload>(
		activeStoryId ? capturesByStory[activeStoryId] ?? { images: {}, inspect: {} } : { images: {}, inspect: {} },
	);
	const activeCaptures = $derived(activePayload.images);
	const activeInspectByCapture = $derived(activePayload.inspect);
	const capturesLoading = $derived(activeStoryId !== null && loadingCapturesFor === activeStoryId);

	const presetOptions = $derived([
		{ value: 'flow-default', label: 'Saved flow layout' },
		...VIEWPORT_PRESETS.filter((p) => p.platform === platform).map((p) => ({ value: p.id, label: p.label })),
	]);

	const activePreset = $derived(
		presetId === 'flow-default' ? null : VIEWPORT_PRESETS.find((p) => p.id === presetId) ?? null,
	);

	$effect(() => {
		if (!presetOptions.some((o) => o.value === presetId)) {
			presetId = 'flow-default';
		}
	});

	const baseDoc = $derived.by<NomiFlowDocument | null>(() => {
		if (!activeStory) return null;
		const edited = docsByStory[activeStory.id];
		if (edited) return edited;
		if (!activeStory.flowJson) return null;
		try {
			return JSON.parse(activeStory.flowJson) as NomiFlowDocument;
		} catch {
			return null;
		}
	});

	const activeRawJson = $derived.by(() => {
		if (!activeStory) return null;
		if (baseDoc && activePreset) {
			return JSON.stringify(applyViewportPreview(baseDoc, activePreset.width, activePreset.height, activePreset.viewport));
		}
		if (baseDoc) return JSON.stringify(baseDoc);
		return activeStory.flowJson;
	});

	const activeScene = $derived(activeRawJson ? parseNomiFlow(activeRawJson) : null);
	const selectedInspectFrame = $derived(
		activeScene && selectedInspect ? activeScene.frames.find((f) => f.id === selectedInspect!.frameId) ?? null : null,
	);
	const selectedInspectElement = $derived.by<FlowInspectElement | null>(() => {
		if (!selectedInspectFrame || !selectedInspect) return null;
		const rel = resolveFrameCapturePath(selectedInspectFrame, theme);
		if (!rel) return null;
		return (activeInspectByCapture[rel] ?? []).find((el) => el.id === selectedInspect!.elementId) ?? null;
	});
	const isDirty = $derived(activeStory ? !!dirtyByStory[activeStory.id] : false);
	const canUndo = $derived(activeStory ? (undoByStory[activeStory.id]?.length ?? 0) > 0 : false);
	const canRedo = $derived(activeStory ? (redoByStory[activeStory.id]?.length ?? 0) > 0 : false);
	const allLive = $derived(
		!!activeScene &&
			activeScene.frames.length > 0 &&
			activeScene.frames.every((f) => !f.liveRoute || liveFrameIds.includes(f.id)),
	);

	const domainGroups = $derived.by(() => {
		const map = new Map<string, FlowStoryRecord[]>();
		for (const story of stories) {
			if (!matchesAuthFilter(getStoryAuthSurface(story), sidebarAuthFilter)) continue;
			const list = map.get(story.domain) ?? [];
			list.push(story);
			map.set(story.domain, list);
		}
		const ordered = domains.length > 0 ? domains.map((d) => d.id) : [...map.keys()];
		return ordered
			.filter((id) => (map.get(id)?.length ?? 0) > 0)
			.map((id) => ({
				id,
				title: domains.find((d) => d.id === id)?.title ?? id,
				stories: map.get(id) ?? [],
			}));
	});

	const domainOptions = $derived(
		(domains.length > 0 ? domains : [{ id: 'AUTH', title: 'Auth' }]).map((d) => ({
			value: d.id,
			label: `${d.id} — ${d.title}`,
		})),
	);

	const paletteItems = $derived<CommandItem[]>([
		{ id: '__overview', group: 'Index', label: 'Overview — all flows', meta: `${stories.length} stories` },
		...stories.map((s) => ({
			id: s.id,
			group: s.domain,
			label: `${s.id} · ${s.title}`,
			meta: s.capturedFrameCount > 0 ? `${s.status} · ${s.capturedFrameCount} shots` : s.status,
		})),
	]);

	function pushToast(title: string, detail?: string, tone: ToastEntry['tone'] = 'ok') {
		const id = Date.now() + Math.random();
		toasts = [...toasts.slice(-2), { id, title, detail, tone }];
		setTimeout(() => {
			toasts = toasts.filter((t) => t.id !== id);
		}, 3200);
	}

	function setThemeInstant(next: FlowTheme) {
		if (next === theme) return;
		switchingTheme = true;
		theme = next;
		if (browser) {
			const nextUrl = new URL(window.location.href);
			nextUrl.searchParams.set('theme', next);
			window.history.replaceState({}, '', nextUrl);
			requestAnimationFrame(() => {
				requestAnimationFrame(() => {
					switchingTheme = false;
				});
			});
		} else {
			switchingTheme = false;
		}
	}

	function selectStory(storyId: string | null, focusFrameId?: string) {
		setTimeout(() => {
			activeStoryId = storyId;
			selectedFrameId = focusFrameId ?? null;
			selectedEdgeId = null;
			selectedInspect = null;
			liveFrameIds = [];
			mobileDrawerOpen = false;
			pendingFocusFrameId = focusFrameId ?? null;
			if (browser) {
				const nextUrl = new URL(window.location.href);
				if (storyId) nextUrl.searchParams.set('story', storyId);
				else nextUrl.searchParams.set('story', 'overview');
				if (focusFrameId) nextUrl.searchParams.set('frame', focusFrameId);
				else nextUrl.searchParams.delete('frame');
				window.history.replaceState({}, '', nextUrl);
			}
		}, 0);
	}

	$effect(() => {
		if (!pendingFocusFrameId || !activeScene || !canvasRef) return;
		const targetId = pendingFocusFrameId;
		if (activeScene.frames.some((f) => f.id === targetId)) {
			pendingFocusFrameId = null;
			void tick().then(() => canvasRef?.focusFrame(targetId));
		}
	});

	function currentWorkingDoc(): NomiFlowDocument | null {
		if (!activeScene) return null;
		return activeScene.doc;
	}

	function recordUndoPoint() {
		if (!activeStory) return;
		const snap = currentWorkingDoc();
		if (!snap) return;
		const stack = undoByStory[activeStory.id] ?? [];
		undoByStory = { ...undoByStory, [activeStory.id]: [...stack.slice(-29), snap] };
		redoByStory = { ...redoByStory, [activeStory.id]: [] };
	}

	function commitDoc(storyId: string, nextDoc: NomiFlowDocument, recordHistory = true) {
		if (recordHistory) recordUndoPoint();
		docsByStory = { ...docsByStory, [storyId]: nextDoc };
		dirtyByStory = { ...dirtyByStory, [storyId]: true };
		if (presetId !== 'flow-default') presetId = 'flow-default';
	}

	function handleMoveFrame(frameId: string, x: number, y: number) {
		if (!activeStory || !activeScene) return;
		commitDoc(activeStory.id, moveFrame(activeScene.doc, frameId, x, y), false);
	}

	function handleResizeFrame(frameId: string, width: number, height: number) {
		if (!activeStory || !activeScene) return;
		commitDoc(activeStory.id, resizeFrame(activeScene.doc, frameId, width, height), false);
	}

	function handleUpdateFrame(frameId: string, patch: Partial<FlowFrame>) {
		if (!activeStory || !activeScene) return;
		commitDoc(activeStory.id, updateFrame(activeScene.doc, frameId, patch));
	}

	function handleCreateEdge(
		fromFrameId: string,
		toFrameId: string,
		fromSide: FlowEdgeSide,
		toSide: FlowEdgeSide,
	) {
		if (!activeStory || !activeScene) return;
		const { doc, edgeId } = addEdge(activeScene.doc, {
			fromFrameId,
			toFrameId,
			fromSide,
			toSide,
			label: 'Next step',
			kind: 'happy',
		});
		commitDoc(activeStory.id, doc);
		selectedFrameId = null;
		selectedEdgeId = edgeId;
		inspectorOpen = true;
		pushToast('Connected flow arrow', 'Edit label in the inspector.');
	}

	function handleUpdateEdge(edgeId: string, patch: Partial<FlowEdge>) {
		if (!activeStory || !activeScene) return;
		commitDoc(activeStory.id, updateEdge(activeScene.doc, edgeId, patch));
	}

	function handleDeleteEdge(edgeId: string) {
		if (!activeStory || !activeScene) return;
		commitDoc(activeStory.id, deleteEdge(activeScene.doc, edgeId));
		if (selectedEdgeId === edgeId) selectedEdgeId = null;
	}

	function handleDeleteFrame(frameId: string) {
		if (!activeStory || !activeScene) return;
		commitDoc(activeStory.id, deleteFrame(activeScene.doc, frameId));
		if (selectedFrameId === frameId) selectedFrameId = null;
	}

	function handleDeleteSelected() {
		if (selectedEdgeId) handleDeleteEdge(selectedEdgeId);
		else if (selectedFrameId) handleDeleteFrame(selectedFrameId);
	}

	function handleAddFrame() {
		if (!activeStory || !activeScene) return;
		const rightmost = activeScene.frames.reduce((max, f) => Math.max(max, f.x + f.width), -140);
		const targetW = activePreset?.width ?? 1280;
		const targetH = activePreset?.height ?? 800;
		const targetVp = activePreset?.viewport ?? 'desktop';
		const { doc, frameId } = addFrame(activeScene.doc, {
			name: `${activeStory.id} / Screen ${activeScene.frames.length + 1}`,
			x: rightmost + 140,
			y: 0,
			width: targetW,
			height: targetH,
			state: 'populated',
			viewport: targetVp,
			platform,
			liveRoute: routeToLivePath(activeStory.routes[0] ?? '/'),
		});
		commitDoc(activeStory.id, doc);
		selectedEdgeId = null;
		selectedFrameId = frameId;
		inspectorOpen = true;
	}

	function handleUndo() {
		if (!activeStory) return;
		const stack = undoByStory[activeStory.id] ?? [];
		if (stack.length === 0) return;
		const previous = stack[stack.length - 1];
		const currentDoc = docsByStory[activeStory.id] ?? activeScene?.doc;
		undoByStory = { ...undoByStory, [activeStory.id]: stack.slice(0, -1) };
		if (currentDoc) {
			redoByStory = { ...redoByStory, [activeStory.id]: [...(redoByStory[activeStory.id] ?? []), currentDoc] };
		}
		docsByStory = { ...docsByStory, [activeStory.id]: previous };
		dirtyByStory = { ...dirtyByStory, [activeStory.id]: true };
	}

	function handleRedo() {
		if (!activeStory) return;
		const stack = redoByStory[activeStory.id] ?? [];
		if (stack.length === 0) return;
		const restored = stack[stack.length - 1];
		const currentDoc = docsByStory[activeStory.id] ?? activeScene?.doc;
		redoByStory = { ...redoByStory, [activeStory.id]: stack.slice(0, -1) };
		if (currentDoc) {
			undoByStory = { ...undoByStory, [activeStory.id]: [...(undoByStory[activeStory.id] ?? []), currentDoc] };
		}
		docsByStory = { ...docsByStory, [activeStory.id]: restored };
		dirtyByStory = { ...dirtyByStory, [activeStory.id]: true };
	}

	function downloadTextFile(filename: string, content: string, mime: string) {
		const blob = new Blob([content], { type: mime });
		const url = URL.createObjectURL(blob);
		const a = document.createElement('a');
		a.href = url;
		a.download = filename;
		a.click();
		URL.revokeObjectURL(url);
	}

	function downloadFlowFile(story: FlowStoryRecord, doc: NomiFlowDocument) {
		downloadTextFile(`${story.id}-${story.slug}.flow.json`, `${JSON.stringify(doc, null, 2)}\n`, 'application/json');
		pushToast('Downloaded .flow.json', `${story.id}-${story.slug}.flow.json`);
	}

	function handleImportFlow(rawJson: string) {
		if (!activeStory) return;
		const result = importRawFlowIntoStory(rawJson, activeStory.id, activeStory.routes[0] ?? '/');
		if (!result.doc) {
			pushToast('Could not import flow file', result.errors[0] ?? 'Invalid flow manifest.', 'danger');
			return;
		}
		commitDoc(activeStory.id, result.doc);
		editMode = true;
		pushToast('Imported .flow.json', 'Review changes and click Save flow to sync to the repo.');
	}

	async function persistFlow(story: FlowStoryRecord, doc: NomiFlowDocument) {
		const fileName = `${story.id}-${story.slug}.flow.json`;
		const formatted = `${JSON.stringify(doc, null, 2)}\n`;
		if (!canWriteDisk && !canSaveAnywhere) {
			pendingAction = () => void persistFlow(story, doc);
			githubDialogOpen = true;
			return;
		}
		saving = true;
		try {
			const endpoint = canWriteDisk ? '/__flows/save' : '/api/flows/save';
			const res = await fetch(endpoint, {
				method: 'POST',
				headers: canWriteDisk ? { 'Content-Type': 'application/json' } : hostedHeaders(),
				body: JSON.stringify({ file: fileName, json: formatted }),
			});
			const data = (await res.json()) as {
				ok?: boolean;
				path?: string;
				branch?: string;
				prUrl?: string | null;
				prNumber?: number | null;
				message?: string;
			};
			if (res.status === 401 && !canWriteDisk) {
				pendingAction = () => void persistFlow(story, doc);
				githubDialogOpen = true;
				return;
			}
			if (!res.ok || !data.ok) {
				pushToast('Could not save flow file', data.message ?? 'Check your connection and try again.', 'danger');
				return;
			}
			stories = stories.map((s) =>
				s.id === story.id ? { ...s, flowPath: `docs/ux/flows/${fileName}`, flowJson: formatted } : s,
			);
			dirtyByStory = { ...dirtyByStory, [story.id]: false };
			if (data.prUrl) {
				lastPr = { number: data.prNumber ?? null, url: data.prUrl, branch: data.branch ?? 'staging' };
				pushToast(data.prNumber ? `Opened PR #${data.prNumber}` : 'Saved to GitHub branch', data.path ?? fileName);
			} else {
				pushToast('Saved to repository', data.path ?? `docs/ux/flows/${fileName}`);
			}
		} catch {
			pushToast('Could not reach save service', 'Use Download .flow.json or try again.', 'danger');
		} finally {
			saving = false;
		}
	}

	async function handleCreateStarterFlow(story: FlowStoryRecord) {
		const starter = createStarterFlowForStory({
			id: story.id,
			slug: story.slug,
			title: story.title,
			domain: story.domain,
			routes: story.routes,
			userStory: story.userStory,
			happyPath: story.happyPath,
			states: story.states,
		});
		docsByStory = { ...docsByStory, [story.id]: starter };
		activeStoryId = story.id;
		editMode = true;
		await persistFlow(story, starter);
	}

	function slugify(value: string): string {
		return value
			.toLowerCase()
			.replace(/[^a-z0-9]+/g, '-')
			.replace(/^-+|-+$/g, '');
	}

	async function handleCreateStory(event: SubmitEvent) {
		event.preventDefault();
		newStoryError = '';
		const slug = (newSlug || slugify(newTitle)).trim();
		const title = newTitle.trim();
		const route = newRoute.trim() || '/';
		if (!title || !slug) {
			newStoryError = 'Enter a story title to generate its ID and .flow.json manifest.';
			return;
		}
		if (!canWriteDisk && !canSaveAnywhere) {
			githubDialogOpen = true;
			return;
		}
		creatingStory = true;
		try {
			const endpoint = canWriteDisk ? '/__flows/create-story' : '/api/flows/create-story';
			const res = await fetch(endpoint, {
				method: 'POST',
				headers: canWriteDisk ? { 'Content-Type': 'application/json' } : hostedHeaders(),
				body: JSON.stringify({ domain: newDomain, slug, title, route }),
			});
			const data = (await res.json()) as {
				ok?: boolean;
				story?: FlowStoryRecord;
				domains?: FlowDomainMeta[];
				branch?: string;
				prUrl?: string | null;
				prNumber?: number | null;
				message?: string;
			};
			if (res.status === 401 && !canWriteDisk) {
				githubDialogOpen = true;
				return;
			}
			if (!res.ok || !data.ok || !data.story) {
				newStoryError = data.message ?? 'Could not create user story.';
				return;
			}
			stories = [...stories, data.story];
			if (data.domains) domains = data.domains;
			createDialogOpen = false;
			newTitle = '';
			newSlug = '';
			selectStory(data.story.id);
			editMode = true;
			if (data.prUrl) {
				lastPr = { number: data.prNumber ?? null, url: data.prUrl, branch: data.branch ?? 'staging' };
				pushToast(data.prNumber ? `Created ${data.story.id} (PR #${data.prNumber})` : `Created ${data.story.id}`, 'Synced to GitHub.');
			} else {
				pushToast('Created user story + flow', `${data.story.id} synced to docs/ux/flows/.`);
			}
		} catch {
			newStoryError = 'Could not reach the flow service.';
		} finally {
			creatingStory = false;
		}
	}

	async function handleConnectGitHub(event: SubmitEvent) {
		event.preventDefault();
		const cleaned = githubTokenInput.trim();
		if (!cleaned) return;
		userGitHubToken = cleaned;
		try {
			sessionStorage.setItem(TOKEN_STORAGE_KEY, cleaned);
		} catch {
			userGitHubToken = cleaned;
		}
		githubDialogOpen = false;
		githubTokenInput = '';
		await syncHostedConfig(cleaned);
		pushToast('GitHub connected', 'Saves will open pull requests targeting staging.');
		const queued = pendingAction;
		pendingAction = null;
		queued?.();
	}

	async function copyTextToClipboard(text: string): Promise<boolean> {
		try {
			if (navigator.clipboard?.writeText) {
				await navigator.clipboard.writeText(text);
				return true;
			}
		} catch {
			void 0;
		}
		try {
			const ta = document.createElement('textarea');
			ta.value = text;
			ta.style.position = 'fixed';
			ta.style.opacity = '0';
			ta.style.pointerEvents = 'none';
			document.body.appendChild(ta);
			ta.select();
			const ok = document.execCommand('copy');
			ta.remove();
			return ok;
		} catch {
			return false;
		}
	}

	async function handleCopySnippet(title: string, text: string) {
		const ok = await copyTextToClipboard(text);
		if (ok) {
			pushToast(title, text.split('\n')[0]);
		} else {
			pushToast('Clipboard unavailable', 'Copy from the inspector instead.', 'warn');
		}
	}

	async function handleCopyFlowJson() {
		if (!activeScene) return;
		const ok = await copyTextToClipboard(`${JSON.stringify(activeScene.doc, null, 2)}\n`);
		if (ok) {
			pushToast('Copied .flow.json', 'Paste into docs/ux/flows/<ID>-<slug>.flow.json.');
		} else {
			pushToast('Clipboard unavailable', 'Use Download .flow.json instead.', 'warn');
		}
	}

	function handleCopyStoryPrompt() {
		if (!activeStory || !activeScene) return;
		const storySnap = activeStory;
		const framesSnap = activeScene.frames;
		const edgesSnap = activeScene.edges;
		const frameIdSnap = selectedFrameId;
		setTimeout(() => {
			const prompt = buildStoryFlowPrompt(storySnap, framesSnap, edgesSnap, frameIdSnap);
			void handleCopySnippet(`Copied ${storySnap.id} flow prompt`, prompt);
		}, 0);
	}

	async function handleSelectDeploy(entry: FlowDeployEntry) {
		selectedDeployId = entry.id;
		if (!canWriteDisk && activeStory && activeStory.flowPath) {
			const fileName = `${activeStory.id}-${activeStory.slug}.flow.json`;
			try {
				const res = await fetch(
					`/api/flows/doc?file=${encodeURIComponent(fileName)}&ref=${encodeURIComponent(entry.sha || entry.branch)}`,
					{ headers: hostedHeaders() },
				);
				if (res.ok) {
					const data = (await res.json()) as { ok?: boolean; json?: string };
					if (data.ok && data.json) {
						docsByStory = { ...docsByStory, [activeStory.id]: JSON.parse(data.json) as NomiFlowDocument };
						dirtyByStory = { ...dirtyByStory, [activeStory.id]: false };
						pushToast('Loaded live snapshot', `${entry.branch} · ${entry.sha}`, 'info');
						return;
					}
				}
			} catch {
				pushToast('Could not fetch branch file', 'Opening snapshot URL instead.', 'info');
			}
		}
		if (entry.url && entry.url.startsWith('http') && browser && window.location.href.startsWith('http')) {
			const target = new URL(entry.url);
			if (activeStoryId) target.searchParams.set('story', activeStoryId);
			if (target.origin !== window.location.origin) {
				window.open(target.toString(), '_blank', 'noopener,noreferrer');
				return;
			}
		}
		pushToast('Viewing snapshot', `${entry.branch} · ${entry.sha}`, 'info');
	}

	function toggleLiveFrame(frameId: string) {
		liveFrameIds = liveFrameIds.includes(frameId)
			? liveFrameIds.filter((id) => id !== frameId)
			: [...liveFrameIds, frameId];
	}

	function toggleAllLive() {
		if (!activeScene) return;
		if (allLive) {
			liveFrameIds = [];
		} else {
			liveFrameIds = activeScene.frames.filter((f) => !!f.liveRoute).map((f) => f.id);
		}
	}

	function handleGlobalKey(event: KeyboardEvent) {
		if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
			event.preventDefault();
			paletteOpen = !paletteOpen;
		}
	}
</script>

<svelte:window onkeydown={handleGlobalKey} />

<svelte:head>
	<title>{activeStory ? `${activeStory.id} · Nomi Flows` : 'Nomi Flows — UI Flow Book'}</title>
	<meta name="robots" content="noindex, nofollow" />
</svelte:head>

<div class="fl-root" data-nv-root data-theme={theme} data-theme-switching={switchingTheme ? '' : undefined}>
	<header class="fl-topbar">
		<div class="fl-top-left">
			<Button
				variant="ghost"
				size="sm"
				iconOnly
				ariaLabel="Toggle sidebar"
				onclick={() => {
					if (browser && window.innerWidth < 1024) mobileDrawerOpen = !mobileDrawerOpen;
					else sidebarOpen = !sidebarOpen;
				}}
			>
				<Icon icon={PanelLeft} size={16} />
			</Button>

			<button type="button" class="fl-brand" onclick={() => selectStory(null)}>
				<Mascot agent="nomi" size={20} live={false} />
				<span class="fl-brand-name">Nomi Flows</span>
			</button>

			<DeploySwitcher
				{deploys}
				currentEnv={hostConfig.env}
				currentBranch={catalog.currentBranch}
				{selectedDeployId}
				onselect={(entry) => void handleSelectDeploy(entry)}
			/>
		</div>

		<div class="fl-top-right">
			<nav class="fl-nav-links" aria-label="Design portals">
				<a href="/ds" class="fl-nav-link">Design System</a>
			</nav>

			{#if !canWriteDisk && !hostConfig.serverGitHubConfigured}
				<div class="fl-seg-hide-sm">
					<Button variant="ghost" size="sm" onclick={() => (githubDialogOpen = true)}>
						<Icon icon={KeyRound} size={13} />
						<span>{userGitHubToken ? 'GitHub connected' : 'Connect GitHub'}</span>
					</Button>
				</div>
			{/if}

			<div class="fl-seg-hide-sm">
				<Segmented
					size="sm"
					ariaLabel="Platform"
					bind:value={platform}
					options={[
						{ value: 'web', label: 'Web' },
						{ value: 'native', label: 'Native' },
					]}
				/>
			</div>

			<Segmented
				size="sm"
				ariaLabel="Theme"
				value={theme}
				onchange={(val) => setThemeInstant(val as FlowTheme)}
				options={[
					{ value: 'light', label: 'Light' },
					{ value: 'dark', label: 'Dark' },
				]}
			/>

			<div class="fl-preset-wrap">
				<Select bind:value={presetId} options={presetOptions} />
			</div>
		</div>
	</header>

	{#if lastPr}
		<div class="fl-pr-bar" role="status">
			<span>
				{lastPr.number ? `Pull request #${lastPr.number} opened` : 'Changes pushed'} on <code>{lastPr.branch}</code>
			</span>
			<a href={lastPr.url} target="_blank" rel="noopener noreferrer" class="fl-pr-link">
				<span>Open on GitHub</span>
				<Icon icon={ArrowUpRight} size={13} />
			</a>
			<button type="button" class="fl-pr-close" aria-label="Dismiss pull request notice" onclick={() => (lastPr = null)}>
				<Icon icon={X} size={13} />
			</button>
		</div>
	{/if}

	<div class="fl-body">
		{#if mobileDrawerOpen}
			<div class="fl-drawer-scrim" role="presentation" onpointerdown={() => (mobileDrawerOpen = false)}></div>
		{/if}

		{#if sidebarOpen || mobileDrawerOpen}
			<aside class="fl-sidebar" data-mobile-open={mobileDrawerOpen} aria-label="Flow navigation">
				<div class="fl-side-top">
					<Segmented
						size="sm"
						ariaLabel="Sidebar view"
						bind:value={sidebarMode}
						options={[
							{ value: 'pages', label: 'Pages' },
							{ value: 'dev', label: 'Dev' },
						]}
					/>
					{#if sidebarMode === 'pages'}
						<div class="fl-side-tools">
							<button type="button" class="fl-search-btn" onclick={() => (paletteOpen = true)}>
								<Icon icon={Search} size={13} />
								<span>Jump to story…</span>
								<kbd>⌘K</kbd>
							</button>
							<Button variant="secondary" size="sm" iconOnly ariaLabel="New user story" onclick={() => (createDialogOpen = true)}>
								<Icon icon={Plus} size={14} />
							</Button>
						</div>
						<Segmented
							size="sm"
							ariaLabel="Filter sidebar by auth state"
							bind:value={sidebarAuthFilter}
							options={[
								{ value: 'all', label: 'All' },
								{ value: 'public', label: 'Public' },
								{ value: 'signed-in', label: 'Signed in' },
							]}
						/>
					{/if}
				</div>

				{#if sidebarMode === 'dev'}
					<DevSidebar
						story={activeStory}
						scene={activeScene}
						{theme}
						inspectByCapture={activeInspectByCapture}
						{selectedFrameId}
						{selectedInspect}
						{allLive}
						onselectFrame={(id) => {
							selectedEdgeId = null;
							selectedInspect = null;
							selectedFrameId = id;
							canvasRef?.focusFrame(id);
						}}
						onselectInspect={(frameId, el) => {
							selectedEdgeId = null;
							selectedFrameId = frameId;
							selectedInspect = { frameId, elementId: el.id };
							inspectorOpen = true;
							mobileDrawerOpen = false;
							void tick().then(() => canvasRef?.focusInspectElement(frameId, el));
						}}
						ondownloadFlow={() => activeStory && activeScene && downloadFlowFile(activeStory, activeScene.doc)}
						onimportFlow={handleImportFlow}
						ontoggleAllLive={toggleAllLive}
					/>
				{:else}
					<nav class="fl-tree" data-nv-scroll aria-label="User stories">
						<span class="fl-group-kicker">INDEX</span>
						<button
							type="button"
							class="fl-tree-item"
							data-active={activeStoryId === null}
							onclick={() => selectStory(null)}
						>
							<Icon icon={LayoutGrid} size={14} />
							<span>Overview</span>
							<span class="fl-count">{stories.length}</span>
						</button>

						<span class="fl-group-kicker">FEATURES</span>
						{#each domainGroups as group (group.id)}
							{@const collapsed = !!collapsedDomains[group.id]}
							<div class="fl-domain-block">
								<button
									type="button"
									class="fl-domain-btn"
									aria-expanded={!collapsed}
									onclick={() => (collapsedDomains = { ...collapsedDomains, [group.id]: !collapsed })}
								>
									<Icon icon={collapsed ? ChevronRight : ChevronDown} size={13} />
									<span class="fl-domain-name">{group.title}</span>
									<span class="fl-count">{group.stories.length}</span>
								</button>

								{#if !collapsed}
									<div class="fl-story-list">
										{#each group.stories as story (story.id)}
											<button
												type="button"
												class="fl-story-btn"
												data-active={activeStoryId === story.id}
												onclick={() => selectStory(story.id)}
											>
												<span class="fl-status-dot" data-status={story.status} aria-hidden="true"></span>
												<span class="fl-story-label">{story.id} · {story.title}</span>
												{#if story.capturedFrameCount > 0}
													<span class="fl-shot-tag" title="Live captured screenshots">{story.capturedFrameCount}</span>
												{:else if story.flowJson || docsByStory[story.id]}
													<span class="fl-spec-tag" title="Flow manifest">spec</span>
												{/if}
											</button>
											{#if activeStoryId === story.id && activeScene && activeScene.frames.length > 0}
												<div class="fl-frame-sublist" aria-label={`${story.id} screens`}>
													{#each activeScene.frames as frame (frame.id)}
														<button
															type="button"
															class="fl-frame-subbtn"
															data-active={selectedFrameId === frame.id}
															onclick={() => {
																selectedEdgeId = null;
																selectedInspect = null;
																selectedFrameId = frame.id;
																mobileDrawerOpen = false;
																canvasRef?.focusFrame(frame.id);
															}}
														>
															<span class="fl-sub-dot" data-state={frame.state} aria-hidden="true"></span>
															<span class="fl-sub-label">{frame.name}</span>
														</button>
													{/each}
												</div>
											{/if}
										{/each}
									</div>
								{/if}
							</div>
						{/each}
					</nav>
				{/if}
			</aside>
		{/if}

		<main class="fl-main">
			{#if !activeStory}
				<OverviewGrid
					{stories}
					{domains}
					{theme}
					{canWriteDisk}
					loadStoryImages={async (id) => (await ensureStoryCaptures(id)).images}
					onopen={(id, frameId) => selectStory(id, frameId)}
					oncreateFlow={(story) => void handleCreateStarterFlow(story)}
				/>
			{:else if !activeScene}
				<div class="fl-empty-stage" data-nv-dot-canvas>
					<div class="fl-empty-card">
						<StateBanner
							kind="empty"
							title={`${activeStory.id} has no flow map yet`}
							detail="Every user story pairs its spec with a repo-synced .flow.json canvas and real captured screenshots."
							actionLabel="Create starter flow"
							onAction={() => void handleCreateStarterFlow(activeStory)}
						/>
					</div>
				</div>
			{:else if activeScene.parseError}
				<div class="fl-empty-stage" data-nv-dot-canvas>
					<div class="fl-empty-card">
						<StateBanner
							kind="error"
							title={`Could not open ${activeStory.id} flow file`}
							detail="The file could not be read as a valid .flow.json manifest. Reset it to a starter flow or fix the JSON."
							actionLabel="Create clean starter flow"
							onAction={() => void handleCreateStarterFlow(activeStory)}
						/>
					</div>
				</div>
			{:else}
				<div class="fl-canvas-wrap">
					<FlowCanvas
						bind:this={canvasRef}
						scene={activeScene}
						{theme}
						captures={activeCaptures}
						inspectByCapture={activeInspectByCapture}
						{capturesLoading}
						presetKey={presetId}
						devMode={sidebarMode === 'dev'}
						{editMode}
						dirty={isDirty}
						{saving}
						{saveLabel}
						appOrigin={hostConfig.appOrigin}
						landingOrigin={hostConfig.landingOrigin}
						{selectedFrameId}
						{selectedEdgeId}
						{selectedInspect}
						{liveFrameIds}
						{canUndo}
						{canRedo}
						{inspectorOpen}
						onselectFrame={(id) => {
							selectedFrameId = id;
							if (id && editMode) inspectorOpen = true;
						}}
						onselectEdge={(id) => {
							selectedEdgeId = id;
							if (id) inspectorOpen = true;
						}}
						onselectInspect={(sel) => {
							selectedInspect = sel;
							if (sel) inspectorOpen = true;
						}}
						onbeginGesture={recordUndoPoint}
						onmoveFrame={handleMoveFrame}
						onresizeFrame={handleResizeFrame}
						oncreateEdge={handleCreateEdge}
						onaddFrame={handleAddFrame}
						ondeleteSelected={handleDeleteSelected}
						ontoggleEdit={() => {
							editMode = !editMode;
							if (editMode) {
								selectedInspect = null;
								inspectorOpen = true;
							}
						}}
						ontoggleInspector={() => (inspectorOpen = !inspectorOpen)}
						ontoggleLiveFrame={toggleLiveFrame}
						oncopyPrompt={() => void handleCopyStoryPrompt()}
						onundo={handleUndo}
						onredo={handleRedo}
						onsave={() => activeStory && activeScene && void persistFlow(activeStory, activeScene.doc)}
					/>

					{#if inspectorOpen}
						<FlowInspector
							story={activeStory}
							scene={activeScene}
							{editMode}
							{selectedFrameId}
							{selectedEdgeId}
							{selectedInspectElement}
							selectedInspectFrameName={selectedInspectFrame?.name ?? null}
							{liveFrameIds}
							onclose={() => (inspectorOpen = false)}
							onupdateFrame={handleUpdateFrame}
							onupdateEdge={handleUpdateEdge}
							ondeleteEdge={handleDeleteEdge}
							ondeleteFrame={handleDeleteFrame}
							ontoggleLiveFrame={toggleLiveFrame}
							ondownloadFlow={() => activeStory && activeScene && downloadFlowFile(activeStory, activeScene.doc)}
							oncopyFlow={() => void handleCopyFlowJson()}
							oncopySnippet={(title, text) => void handleCopySnippet(title, text)}
						/>
					{/if}
				</div>
			{/if}
		</main>
	</div>

	<CommandPalette
		bind:open={paletteOpen}
		items={paletteItems}
		placeholder="Jump to a user story or domain…"
		onselect={(item) => selectStory(item.id === '__overview' ? null : item.id)}
	/>

	<Dialog bind:open={createDialogOpen} title="New user story + flow" size="sm">
		<form id="create-story-form" class="fl-form" onsubmit={handleCreateStory}>
			<Select label="Domain" bind:value={newDomain} options={domainOptions} />
			<Input
				label="Story title"
				placeholder="cth. Export invoice PDF for clients"
				value={newTitle}
				oninput={(val) => {
					newTitle = val;
					if (!newSlug || newSlug === slugify(newTitle.slice(0, -1))) {
						newSlug = slugify(val);
					}
				}}
				required
			/>
			<Input
				label="File slug (kebab-case)"
				placeholder="export-invoice-pdf"
				value={newSlug}
				oninput={(val) => (newSlug = val)}
				required
			/>
			<Input
				label="SvelteKit route"
				placeholder="/(app)/projects/[id]"
				value={newRoute}
				oninput={(val) => (newRoute = val)}
				required
			/>
			{#if newStoryError}
				<p class="fl-form-err" role="alert">{newStoryError}</p>
			{/if}
		</form>
		{#snippet footer()}
			<Button variant="ghost" size="sm" onclick={() => (createDialogOpen = false)}>
				<span>Cancel</span>
			</Button>
			<Button variant="primary" size="sm" type="submit" form="create-story-form" loading={creatingStory}>
				<span>Create story & flow</span>
			</Button>
		{/snippet}
	</Dialog>

	<Dialog bind:open={githubDialogOpen} title="Connect GitHub to save directly" size="sm">
		<form id="connect-github-form" class="fl-form" onsubmit={handleConnectGitHub}>
			<p class="fl-dialog-note">
				Paste a fine-grained GitHub token with <strong>Contents</strong> and <strong>Pull requests</strong> write access on <code>triandamai/nomi-v2</code>. Stored only in this browser tab.
			</p>
			<Input
				label="GitHub personal access token"
				type="password"
				placeholder="github_pat_..."
				value={githubTokenInput}
				oninput={(val) => (githubTokenInput = val)}
				required
			/>
		</form>
		{#snippet footer()}
			{#if activeStory && activeScene}
				<Button
					variant="ghost"
					size="sm"
					onclick={() => {
						githubDialogOpen = false;
						downloadFlowFile(activeStory, activeScene.doc);
					}}
				>
					<span>Download .flow.json instead</span>
				</Button>
			{/if}
			<Button variant="primary" size="sm" type="submit" form="connect-github-form">
				<span>Connect & save PR</span>
			</Button>
		{/snippet}
	</Dialog>

	<Toast items={toasts} />
</div>

<style>
	.fl-root {
		display: flex;
		flex-direction: column;
		height: 100dvh;
		width: 100%;
		overflow: hidden;
		background: var(--nv-bg);
		color: var(--nv-text);
	}

	.fl-topbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		height: var(--nv-topbar-h);
		flex-shrink: 0;
		padding: 0 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.fl-top-left,
	.fl-top-right {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.fl-brand {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 4px 6px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		cursor: pointer;
	}

	.fl-brand-name {
		font-size: 13.5px;
		font-weight: 600;
		white-space: nowrap;
	}

	.fl-nav-links {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		margin-inline-end: 4px;
	}

	.fl-nav-link {
		padding: 5px 8px;
		border-radius: var(--nv-r-xs);
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
		text-decoration: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.fl-nav-link:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.fl-preset-wrap {
		width: 196px;
	}

	.fl-body {
		position: relative;
		display: flex;
		flex: 1;
		min-height: 0;
		overflow: hidden;
	}

	.fl-sidebar {
		display: flex;
		flex-direction: column;
		width: 256px;
		flex-shrink: 0;
		height: 100%;
		border-right: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.fl-side-top {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px 12px 10px;
		border-bottom: 1px solid var(--nv-border);
	}

	.fl-side-tools {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.fl-search-btn {
		display: flex;
		align-items: center;
		gap: 8px;
		flex: 1;
		min-width: 0;
		height: 32px;
		padding: 0 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text-3);
		font-size: 12px;
		cursor: pointer;
		transition: border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.fl-search-btn:hover {
			border-color: var(--nv-input-border);
			color: var(--nv-text-2);
		}
	}

	.fl-search-btn kbd {
		margin-inline-start: auto;
		font-family: var(--font-mono, monospace);
		font-size: 10.5px;
		color: var(--nv-text-3);
	}

	.fl-tree {
		flex: 1;
		overflow-y: auto;
		padding: 10px 8px 28px;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.fl-group-kicker {
		padding: 10px 8px 4px;
		font-family: var(--font-mono, monospace);
		font-size: 10px;
		font-weight: 600;
		letter-spacing: 0.08em;
		color: var(--nv-text-3);
	}

	.fl-tree-item,
	.fl-domain-btn,
	.fl-story-btn {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		min-height: 32px;
		padding: 6px 8px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.fl-tree-item:hover,
		.fl-domain-btn:hover,
		.fl-story-btn:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.fl-tree-item[data-active='true'],
	.fl-story-btn[data-active='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.fl-domain-block {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.fl-domain-name {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-weight: 500;
		color: var(--nv-text);
	}

	.fl-count {
		margin-inline-start: auto;
		font-family: var(--font-mono, monospace);
		font-size: 10.5px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.fl-story-list {
		display: flex;
		flex-direction: column;
		gap: 1px;
		padding-left: 12px;
	}

	.fl-story-label {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
	}

	.fl-status-dot {
		width: 6px;
		height: 6px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-text-3);
	}

	.fl-status-dot[data-status='shipped'] {
		background: var(--nv-accent);
	}

	.fl-status-dot[data-status='building'] {
		background: var(--nv-warn);
	}

	.fl-status-dot[data-status='designed'] {
		background: var(--nv-violet);
	}

	.fl-shot-tag {
		flex-shrink: 0;
		padding: 1px 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-soft);
		font-family: var(--font-mono, monospace);
		font-size: 9.5px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		color: var(--nv-accent-text);
	}

	.fl-spec-tag {
		flex-shrink: 0;
		padding: 1px 5px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		font-family: var(--font-mono, monospace);
		font-size: 9.5px;
		color: var(--nv-text-3);
	}

	.fl-frame-sublist {
		display: flex;
		flex-direction: column;
		gap: 1px;
		margin: 2px 0 6px 14px;
		padding-left: 8px;
		border-left: 1px solid var(--nv-border-strong);
	}

	.fl-frame-subbtn {
		display: flex;
		align-items: center;
		gap: 6px;
		width: 100%;
		min-height: 26px;
		padding: 3px 6px;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-3);
		font-size: 11px;
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.fl-frame-subbtn:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.fl-frame-subbtn[data-active='true'] {
		background: var(--nv-surface-2);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.fl-sub-dot {
		width: 5px;
		height: 5px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
	}

	.fl-sub-dot[data-state='error'] {
		background: var(--nv-danger);
	}

	.fl-sub-dot[data-state='mobile'] {
		background: var(--nv-info);
	}

	.fl-sub-label {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.fl-main {
		flex: 1;
		min-width: 0;
		height: 100%;
		overflow: hidden;
	}

	.fl-canvas-wrap {
		display: flex;
		width: 100%;
		height: 100%;
		overflow: hidden;
	}

	.fl-empty-stage {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 100%;
		height: 100%;
		padding: 24px;
	}

	.fl-empty-card {
		width: min(480px, 100%);
	}

	.fl-form {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.fl-form-err {
		margin: 0;
		font-size: 12.5px;
		color: var(--nv-danger);
	}

	.fl-dialog-note {
		margin: 0;
		font-size: 12.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.fl-dialog-note code {
		padding: 1px 5px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		font-family: var(--font-mono, monospace);
		font-size: 11px;
		color: var(--nv-text);
	}

	.fl-pr-bar {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 7px 14px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 12.5px;
	}

	.fl-pr-bar code {
		font-family: var(--font-mono, monospace);
		font-size: 11.5px;
	}

	.fl-pr-link {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-weight: 600;
		color: var(--nv-accent-text);
		text-decoration: underline;
	}

	.fl-pr-close {
		margin-inline-start: auto;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-accent-text);
		cursor: pointer;
	}

	.fl-drawer-scrim {
		display: none;
	}

	@media (max-width: 1023px) {
		.fl-nav-links,
		.fl-preset-wrap {
			display: none;
		}

		.fl-drawer-scrim {
			display: block;
			position: fixed;
			inset: var(--nv-topbar-h) 0 0 0;
			z-index: 35;
			background: var(--nv-scrim);
		}

		.fl-sidebar {
			position: fixed;
			top: var(--nv-topbar-h);
			left: 0;
			bottom: 0;
			height: auto;
			z-index: 40;
			width: min(296px, 86vw);
			box-shadow: var(--nv-shadow-float);
		}

		.fl-sidebar:not([data-mobile-open='true']) {
			display: none;
		}
	}

	@media (max-width: 640px) {
		.fl-topbar {
			gap: 6px;
			padding: 0 8px;
		}

		.fl-brand-name,
		.fl-seg-hide-sm {
			display: none;
		}
	}
</style>
