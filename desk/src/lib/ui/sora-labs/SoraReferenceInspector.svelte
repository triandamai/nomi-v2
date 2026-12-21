<script lang="ts">
	import {
		Box,
		Check,
		CircleAlert,
		Code,
		Component,
		Copy,
		ExternalLink,
		Film,
		Gem,
		Grid3x3,
		Image as ImageIcon,
		Info,
		Layers,
		LayoutTemplate,
		LoaderCircle,
		MousePointerClick,
		Navigation,
		Paintbrush,
		RefreshCw,
		Shapes,
		Sparkles,
		Table2,
		Type,
		X,
		Zap,
	} from '@lucide/svelte';
	import { isLightHex, type SoraReferenceDetail } from '$lib/domain/sora-labs';
	import Pill from '$lib/ui/Pill.svelte';

	let {
		slug,
		onclose,
	}: {
		slug: string | null;
		onclose: () => void;
	} = $props();

	type ModuleKey =
		| 'overview'
		| 'brand_identity'
		| 'colours'
		| 'typography'
		| 'surfaces'
		| 'layout'
		| 'elevation'
		| 'interactions'
		| 'structure'
		| 'data_display'
		| 'motion_design'
		| 'navigation'
		| 'icons'
		| 'page_sections'
		| 'website_assets'
		| 'logos';

	const MODULES: { key: ModuleKey; label: string; icon: any }[] = [
		{ key: 'overview', label: 'Overview', icon: Info },
		{ key: 'brand_identity', label: 'Brand Identity', icon: Sparkles },
		{ key: 'colours', label: 'Colours', icon: Paintbrush },
		{ key: 'typography', label: 'Typography', icon: Type },
		{ key: 'surfaces', label: 'Surfaces', icon: Layers },
		{ key: 'layout', label: 'Layout', icon: Grid3x3 },
		{ key: 'elevation', label: 'Elevation', icon: Box },
		{ key: 'interactions', label: 'Interactions', icon: MousePointerClick },
		{ key: 'structure', label: 'Structure', icon: LayoutTemplate },
		{ key: 'data_display', label: 'Data Display', icon: Table2 },
		{ key: 'motion_design', label: 'Motion Design', icon: Zap },
		{ key: 'navigation', label: 'Navigation', icon: Navigation },
		{ key: 'icons', label: 'Icons', icon: Shapes },
		{ key: 'page_sections', label: 'Page Sections', icon: Component },
		{ key: 'website_assets', label: 'Website Assets', icon: ImageIcon },
		{ key: 'logos', label: 'Logos', icon: Gem },
	];

	type Rec = Record<string, any>;

	type ColourFamilyCard = {
		name: string;
		category: string;
		hex: string;
		usage: string;
		shades: string[];
		vars: string[];
		group: 'baseline' | 'secondary';
	};

	type TypoCard = {
		role: string;
		size: string;
		weight: string;
		lineHeight: string;
		fontStack: string;
		sample: string;
		tracking: string;
	};

	type ShadowCard = {
		name: string;
		kind: string;
		css: string;
		usageTags: string[];
	};

	type ButtonVariantCard = {
		name: string;
		label: string;
		radius: string;
		description: string;
		sizes: string;
		defaultBg: string;
		defaultText: string;
		defaultBorder: string;
		hoverBg: string;
		hoverText: string;
		hoverBorder: string;
	};

	let activeModule = $state<ModuleKey>('overview');
	let loading = $state(false);
	let errorMsg = $state<string | null>(null);
	let detail = $state<SoraReferenceDetail | null>(null);
	let copiedFeedback = $state<string | null>(null);
	let copiedColor = $state<string | null>(null);
	let logoTileMode = $state<'slate' | 'dark' | 'light'>('slate');
	let failedAssetUrls = $state<Record<string, boolean>>({});
	let failedSvgKeys = $state<Record<string, boolean>>({});
	let feedbackTimer: ReturnType<typeof setTimeout> | undefined;
	let colorTimer: ReturnType<typeof setTimeout> | undefined;

	async function loadDetail(targetSlug: string) {
		loading = true;
		errorMsg = null;
		detail = null;
		try {
			const res = await fetch(`/api/sora-labs/references/${encodeURIComponent(targetSlug)}`);
			if (!res.ok) {
				errorMsg = 'Could not load this reference right now. Try again.';
				return;
			}
			detail = (await res.json()) as SoraReferenceDetail;
		} catch {
			errorMsg = 'Could not reach the server. Check your connection and try again.';
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if (!slug) {
			detail = null;
			errorMsg = null;
			activeModule = 'overview';
			return;
		}
		activeModule = 'overview';
		void loadDetail(slug);
	});

	function mountDialog(d: HTMLDialogElement) {
		if (!d.open) d.showModal();
		return {
			destroy() {
				if (d.open) d.close();
			},
		};
	}

	function asObj(v: unknown): Rec {
		return v && typeof v === 'object' && !Array.isArray(v) ? (v as Rec) : {};
	}

	function asArr(v: unknown): any[] {
		return Array.isArray(v) ? v : [];
	}

	function str(v: unknown, fallback = '—'): string {
		if (typeof v === 'string' && v.trim()) return v.trim();
		if (typeof v === 'number' && Number.isFinite(v)) return String(v);
		return fallback;
	}

	function optStr(v: unknown): string {
		return str(v, '');
	}

	function strList(v: unknown): string[] {
		if (typeof v === 'string' && v.trim()) return [v.trim()];
		if (!Array.isArray(v)) return [];
		return v
			.map((item) => {
				if (typeof item === 'string') return item.trim();
				if (typeof item === 'number' && Number.isFinite(item)) return String(item);
				return '';
			})
			.filter(Boolean);
	}

	function safeHref(url: unknown): string | null {
		if (typeof url !== 'string') return null;
		const trimmed = url.trim();
		if (!trimmed) return null;
		if (/^https?:\/\//i.test(trimmed)) return trimmed;
		if (trimmed.startsWith('/api/sora-labs/')) return trimmed;
		return null;
	}

	function sanitizeColor(value: unknown, fallback = 'transparent'): string {
		if (typeof value !== 'string') return fallback;
		const clean = value.trim();
		if (!clean) return fallback;
		if (/^#[0-9a-fA-F]{3,8}$/.test(clean)) return clean;
		if (/^(rgb|rgba|hsl|hsla|oklch|oklab)\([^;{}]+\)$/i.test(clean)) return clean;
		if (/^(transparent|currentcolor|white|black)$/i.test(clean)) return clean;
		return fallback;
	}

	function sanitizeGradient(value: unknown): string | null {
		if (typeof value !== 'string') return null;
		const clean = value.trim();
		if (!clean) return null;
		if (/^(repeating-)?(linear|radial|conic)-gradient\(/i.test(clean) && !/[;{}]|url\(|expression\(/i.test(clean)) {
			return clean;
		}
		return null;
	}

	function sanitizeShadow(value: unknown): string | null {
		if (typeof value !== 'string') return null;
		const clean = value.trim();
		if (!clean || /^(none|unset|initial|inherit|normal)$/i.test(clean)) return null;
		if (/[;{}]|url\(|expression\(|var\(/i.test(clean)) return null;
		return clean;
	}

	function sanitizeBorderCss(value: unknown): string | null {
		if (typeof value !== 'string') return null;
		const clean = value.trim();
		if (!clean || /^(none|unset|initial|inherit|normal)$/i.test(clean)) return null;
		if (/[;{}]|url\(|expression\(|var\(/i.test(clean)) return null;
		return clean;
	}

	function resolveLogoTileBg(svg: string): string {
		if (logoTileMode === 'dark') return '#0b0b0e';
		if (logoTileMode === 'light') return '#f4f4f5';
		if (svg && !detectLogoBgDark(svg)) return '#f4f4f5';
		return '#52525b';
	}

	function detectLogoBgDark(svg: string): boolean {
		if (logoTileMode === 'dark') return true;
		if (logoTileMode === 'light') return false;
		if (!svg) return true;
		const fills = [...svg.matchAll(/(?:fill|stroke)\s*=\s*["']([^"']+)["']/gi)].map((m) => m[1].trim().toLowerCase());
		const meaningful = fills.filter((f) => f && f !== 'none' && f !== 'currentcolor');
		if (meaningful.length === 0) return true;
		let lightCount = 0;
		let darkCount = 0;
		for (const f of meaningful) {
			if (f === 'white' || f === '#fff' || f === '#ffffff') lightCount += 1;
			else if (f === 'black' || f === '#000' || f === '#000000') darkCount += 1;
			else if (/^#[0-9a-f]{3,8}$/i.test(f)) {
				if (isLightHex(f)) lightCount += 1;
				else darkCount += 1;
			}
		}
		if (darkCount > 0 && lightCount === 0) return false;
		return true;
	}

	function svgToDataUri(rawSvg: unknown): string | null {
		if (typeof rawSvg !== 'string') return null;
		const trimmed = rawSvg.trim();
		if (!trimmed || !/<svg[\s>]/i.test(trimmed) || !/<\/svg>/i.test(trimmed)) return null;
		let cleaned = trimmed
			.replace(/<script[\s\S]*?<\/script>/gi, '')
			.replace(/<foreignObject[\s\S]*?<\/foreignObject>/gi, '')
			.replace(/\son[a-z]+\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+)/gi, '')
			.replace(/javascript\s*:/gi, '');
		if (!/xmlns\s*=/i.test(cleaned)) {
			cleaned = cleaned.replace(/<svg/i, '<svg xmlns="http://www.w3.org/2000/svg"');
		}
		return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(cleaned)}`;
	}

	function isLightColor(color: string): boolean {
		const clean = color.trim();
		if (clean.startsWith('#')) return isLightHex(clean);
		const rgb = clean.match(/rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)/i);
		if (rgb) {
			const toHex = (n: string) => Math.min(255, Math.max(0, Number(n))).toString(16).padStart(2, '0');
			return isLightHex(`#${toHex(rgb[1])}${toHex(rgb[2])}${toHex(rgb[3])}`);
		}
		if (/^white$/i.test(clean)) return true;
		return false;
	}

	function readableText(bg: string, preferred?: string): string {
		const cleanBg = sanitizeColor(bg, '');
		const cleanPref = sanitizeColor(preferred, '');
		if (!cleanBg || cleanBg === 'transparent') {
			return cleanPref || 'var(--color-text)';
		}
		const bgLight = isLightColor(cleanBg);
		if (cleanPref) {
			const prefLight = isLightColor(cleanPref);
			if (prefLight !== bgLight) return cleanPref;
		}
		return bgLight ? '#09090b' : '#fafafa';
	}

	function readableBorder(bg: string, explicit?: string): string {
		const cleanExplicit = sanitizeColor(explicit, '');
		if (cleanExplicit && cleanExplicit !== 'transparent') return cleanExplicit;
		const cleanBg = sanitizeColor(bg, '');
		if (cleanBg && cleanBg !== 'transparent') {
			return isLightColor(cleanBg) ? 'rgba(9,9,11,0.16)' : 'rgba(255,255,255,0.18)';
		}
		return 'var(--color-border-strong)';
	}

	function flashCopied(kind: string) {
		copiedFeedback = kind;
		clearTimeout(feedbackTimer);
		feedbackTimer = setTimeout(() => {
			if (copiedFeedback === kind) copiedFeedback = null;
		}, 1800);
	}

	async function copyText(text: string, label: string) {
		try {
			await navigator.clipboard.writeText(text);
			flashCopied(label);
		} catch {
			errorMsg = 'Clipboard access was blocked by the browser.';
		}
	}

	async function copySwatch(hex: string) {
		if (!hex || hex === '—') return;
		try {
			await navigator.clipboard.writeText(hex);
			copiedColor = hex;
			clearTimeout(colorTimer);
			colorTimer = setTimeout(() => {
				if (copiedColor === hex) copiedColor = null;
			}, 1400);
		} catch {
			// Ignore silent swatch copy rejection.
		}
	}

	const raw = $derived(asObj(detail?.brand_system));
	const norm = $derived(asObj(detail?.normalized_brand_system));
	const meta = $derived(asObj(detail?.metadata));

	const rawProfile = $derived(asObj(raw.profile));
	const rawOverview = $derived(asObj(raw.overview));
	const rawIdentity = $derived(asObj(raw.brand_identity));
	const rawColours = $derived(asObj(raw.colours));
	const rawTypo = $derived(asObj(raw.typography));
	const rawSurfaces = $derived(asObj(raw.surfaces));
	const rawLayout = $derived(asObj(raw.layout));
	const rawElevation = $derived(asObj(raw.elevation));
	const rawInteractions = $derived(asObj(raw.interactions));
	const rawStructure = $derived(asObj(raw.structure));
	const rawDataDisplay = $derived(raw.data_display);
	const rawMotion = $derived(asObj(raw.motion_design));
	const rawNav = $derived(asObj(raw.navigation));
	const rawIcons = $derived(asObj(raw.icons));
	const rawMedia = $derived(asObj(raw.media));

	const brandName = $derived(
		str(
			rawOverview.brand_name,
			str(
				rawIdentity.brand_name,
				str(
					meta.brand_name,
					str(norm?.brand_identity?.brand_name, str(norm?.overview?.title, str(meta.title, str(meta.name, slug ?? 'Reference')))),
				),
			),
		),
	);
	const sourceUrl = $derived(safeHref(rawOverview.url ?? norm.source_url ?? meta.source_url ?? meta.url));
	const heroUrl = $derived(
		optStr(norm.hero_image_url) ||
			optStr(meta.hero_image_url) ||
			(Array.isArray(detail?.images) && typeof detail.images[0] === 'string' ? detail.images[0] : '') ||
			(slug ? `/api/sora-labs/media/${encodeURIComponent(slug)}` : ''),
	);
	const aestheticMode = $derived(str(rawOverview.mode, str(norm?.overview?.aesthetic_mode, str(meta.mode, 'dark'))));
	const vertical = $derived(str(rawOverview.industry, str(rawOverview.vertical, str(norm?.overview?.vertical, str(meta.vertical, 'general')))));
	const pageType = $derived(optStr(rawOverview.page_type));
	const purpose = $derived(str(rawOverview.purpose, str(rawOverview.best_for, str(norm?.overview?.summary, 'Extracted visual reference from the Sora Labs library.'))));
	const mainCta = $derived(
		optStr(rawOverview.main_cta) || optStr(rawOverview.primary_cta) || optStr(rawProfile.main_cta),
	);
	const extractedAt = $derived(optStr(rawOverview.captured_at) || optStr(raw.extracted_at) || optStr(norm.extracted_at));
	const tier = $derived(str(norm.confidence_tier, str(meta.tier, 'standard')));
	const schemaVersion = $derived(optStr(raw.schema_version) || (Object.keys(raw).length > 0 && (raw.data_display || raw.colour_families || rawColours.families) ? '2' : '1'));

	const tasteCard = $derived(asObj(norm.taste_card));
	const rawBaseline = $derived(asObj(rawColours.baseline));
	const tasteGround = $derived(sanitizeColor(tasteCard.ground_hex ?? rawBaseline.ground ?? meta.ground_hex, '#111113'));
	const tasteSurface = $derived(sanitizeColor(tasteCard.surface_hex ?? rawBaseline.surface ?? meta.surface_hex, '#1a1a1f'));
	const tasteInk = $derived(sanitizeColor(tasteCard.ink_hex ?? rawBaseline.ink ?? meta.ink_hex, '#f4f4f5'));
	const tasteAccent = $derived(sanitizeColor(tasteCard.accent_hex ?? rawBaseline.accent ?? meta.accent_hex, '#22c55e'));
	const tasteAccentText = $derived(readableText(tasteAccent));
	const tasteGroundIsLight = $derived(isLightColor(tasteGround));
	const tasteMutedText = $derived(tasteGroundIsLight ? '#52525b' : '#a1a1aa');
	const tasteBorder = $derived(tasteGroundIsLight ? 'rgba(9,9,11,0.12)' : 'rgba(255,255,255,0.12)');

	const styleClass = $derived(asObj(rawIdentity.style_classification));
	const styleAxes = $derived.by(() => {
		const axesSource = asObj(
			styleClass.primary_rationale ?? styleClass.axes ?? styleClass.rationale ?? styleClass.five_axes,
		);
		const pairs: { key: string; label: string; value: string }[] = [];
		const candidates = [
			['color', 'Color'],
			['colour', 'Color'],
			['typography', 'Typography'],
			['shape', 'Shape'],
			['texture', 'Texture'],
			['layout', 'Layout'],
		] as const;
		const seen = new Set<string>();
		for (const [k, label] of candidates) {
			if (seen.has(label)) continue;
			const val = optStr(axesSource[k] ?? axesSource[label] ?? styleClass[k] ?? styleClass[`${k}_rationale`]);
			if (val) {
				seen.add(label);
				pairs.push({ key: k, label, value: val });
			}
		}
		return pairs;
	});

	const colourFamilies = $derived.by((): ColourFamilyCard[] => {
		const parseFamily = (entry: any, group: 'baseline' | 'secondary', idx: number): ColourFamilyCard | null => {
			if (!entry || typeof entry !== 'object') return null;
			const rawShades = asArr(entry.shades ?? entry.sub_shades ?? entry.scale);
			const firstShadeObj = rawShades.find((s) => s && typeof s === 'object') as Rec | undefined;
			const hex = optStr(entry.hex ?? entry.base_hex ?? entry.value ?? firstShadeObj?.hex);
			if (!hex) return null;
			const shadeHexes: string[] = [];
			const collectedVars: string[] = [];
			for (const sh of rawShades) {
				if (typeof sh === 'string' && sh.trim()) shadeHexes.push(sh.trim());
				else if (sh && typeof sh === 'object') {
					const sHex = optStr((sh as Rec).hex ?? (sh as Rec).value);
					if (sHex) shadeHexes.push(sHex);
					for (const a of strList((sh as Rec).aliases ?? (sh as Rec).tokens)) collectedVars.push(a);
				}
			}
			for (const v of strList(entry.css_vars ?? entry.aliases ?? entry.vars ?? entry.tokens)) {
				collectedVars.push(v);
			}
			return {
				name: str(entry.name ?? entry.family ?? entry.role, `${group === 'baseline' ? 'Base' : 'Secondary'} ${idx + 1}`),
				category: str(entry.category ?? firstShadeObj?.role ?? entry.role ?? entry.kind, group),
				hex,
				usage: optStr(entry.usage ?? entry.usage_note ?? entry.note ?? entry.evidence ?? entry.contrast_note),
				shades: shadeHexes,
				vars: [...new Set(collectedVars)],
				group,
			};
		};

		const out: ColourFamilyCard[] = [];
		const rawBaseList = asArr(rawColours.baseline_families ?? rawColours.colour_families);
		const rawSecList = asArr(rawColours.secondary_families ?? rawColours.secondary ?? rawColours.palettes);
		const unifiedList = asArr(rawColours.families);

		for (let i = 0; i < rawBaseList.length; i += 1) {
			const c = parseFamily(rawBaseList[i], 'baseline', i);
			if (c) out.push(c);
		}
		for (let i = 0; i < rawSecList.length; i += 1) {
			const c = parseFamily(rawSecList[i], 'secondary', i);
			if (c) out.push(c);
		}
		for (let i = 0; i < unifiedList.length; i += 1) {
			const grp = String(unifiedList[i]?.group ?? unifiedList[i]?.tier ?? 'baseline').toLowerCase().includes('sec')
				? 'secondary'
				: 'baseline';
			const c = parseFamily(unifiedList[i], grp, i);
			if (c) out.push(c);
		}

		if (out.length === 0 && Object.keys(rawBaseline).length > 0) {
			const baselineRoles = [
				['ground', 'Canvas background'],
				['surface', 'Elevated surface'],
				['ink', 'Primary text'],
				['muted', 'Secondary text'],
				['border', 'Hairline border'],
				['accent', 'Primary action accent'],
			] as const;
			for (const [role, note] of baselineRoles) {
				const hex = optStr(rawBaseline[role]);
				if (hex) {
					out.push({
						name: role,
						category: 'baseline',
						hex,
						usage: note,
						shades: [],
						vars: [`--color-${role}`],
						group: 'baseline',
					});
				}
			}
		}

		if (out.length === 0) {
			const v1Tokens = asArr(norm?.colours?.tokens);
			for (let i = 0; i < v1Tokens.length; i += 1) {
				const tok = v1Tokens[i];
				const c = parseFamily(tok, 'baseline', i);
				if (c) out.push(c);
			}
		}

		const seenHex = new Set<string>();
		const ordered = [
			...out.filter((c) => c.group === 'baseline'),
			...out.filter((c) => c.group === 'secondary'),
		];
		return ordered.filter((c) => {
			const key = c.hex.toLowerCase();
			if (seenHex.has(key)) return false;
			seenHex.add(key);
			return true;
		});
	});

	const baselineColours = $derived(colourFamilies.filter((c) => c.group === 'baseline'));
	const secondaryColours = $derived(colourFamilies.filter((c) => c.group === 'secondary'));

	function parseTypoCards(list: unknown, defaultRole: string): TypoCard[] {
		return asArr(list)
			.filter((entry) => entry && typeof entry === 'object')
			.map((entry, idx) => ({
				role: str(entry.role ?? entry.tag ?? entry.name, `${defaultRole} ${idx + 1}`),
				size: str(entry.font_size ?? entry.size),
				weight: str(entry.font_weight ?? entry.weight),
				lineHeight: str(entry.line_height ?? entry.leading),
				fontStack: optStr(entry.font_stack ?? entry.font_family ?? entry.stack ?? entry.raw_font_stack),
				sample: optStr(entry.sample ?? entry.example ?? entry.text),
				tracking: optStr(entry.letter_spacing ?? entry.tracking),
			}));
	}

	const typoGroups = $derived([
		{ key: 'titles', label: 'Titles', items: parseTypoCards(rawTypo.titles, 'Title') },
		{ key: 'paragraphs', label: 'Paragraphs', items: parseTypoCards(rawTypo.paragraphs, 'Paragraph') },
		{ key: 'labels', label: 'Labels', items: parseTypoCards(rawTypo.labels, 'Label') },
		{ key: 'other', label: 'Other', items: parseTypoCards(rawTypo.other, 'Other') },
	]);
	const hasV2Typo = $derived(typoGroups.some((g) => g.items.length > 0));
	const typoHighlights = $derived(asObj(rawTypo.highlights));

	const surfaceSolids = $derived.by(() => {
		const rawList = asArr(rawSurfaces.solids ?? rawSurfaces.solid_surfaces ?? rawSurfaces.cards);
		return rawList
			.filter((item) => item && typeof item === 'object')
			.map((item, idx) => ({
				name: str(item.name ?? item.role, `Surface ${idx + 1}`),
				color: optStr(item.hex ?? item.color ?? item.value),
				usageTags: strList(item.usage_tags ?? item.tags ?? item.usage),
				notes: optStr(item.notes ?? item.description),
			}));
	});

	const surfaceGradients = $derived.by(() => {
		const rawList = asArr(rawSurfaces.gradient_cards ?? rawSurfaces.gradients);
		return rawList
			.map((item, idx) => {
				if (typeof item === 'string') {
					return { name: `Gradient ${idx + 1}`, css: item, usageTags: [] as string[] };
				}
				if (!item || typeof item !== 'object') return null;
				const css = optStr(item.css ?? item.value ?? item.gradient);
				if (!css) return null;
				return {
					name: str(item.name ?? item.role, `Gradient ${idx + 1}`),
					css,
					usageTags: strList(item.usage_tags ?? item.tags ?? item.usage),
				};
			})
			.filter((g): g is { name: string; css: string; usageTags: string[] } => {
				if (!g) return false;
				return !/gradient\(\s*currentcolor\s*,\s*currentcolor\s*\)/i.test(g.css);
			});
	});

	const layoutBreakpoints = $derived.by(() => {
		const rawBp = rawLayout.breakpoints;
		if (Array.isArray(rawBp)) {
			return rawBp
				.filter((bp) => bp && typeof bp === 'object')
				.map((bp, idx) => ({
					name: str(bp.name ?? bp.label ?? bp.tier, `Breakpoint ${idx + 1}`),
					width: str(bp.width ?? bp.range ?? bp.min_width),
					columns: optStr(bp.columns),
					notes: optStr(bp.notes ?? bp.behavior ?? bp.description),
				}));
		}
		if (rawBp && typeof rawBp === 'object') {
			return Object.entries(rawBp as Rec).map(([name, val]) => {
				if (typeof val === 'string') return { name, width: val, columns: '', notes: '' };
				const obj = asObj(val);
				return {
					name,
					width: str(obj.width ?? obj.range ?? obj.min_width),
					columns: optStr(obj.columns),
					notes: optStr(obj.notes ?? obj.behavior),
				};
			});
		}
		return [];
	});

	const shadowCards = $derived.by((): ShadowCard[] => {
		const list = asArr(rawElevation.shadow_cards ?? rawElevation.shadows);
		return list
			.map((item, idx) => {
				if (typeof item === 'string') {
					return { name: `Shadow ${idx + 1}`, kind: 'shadow', css: item, usageTags: [] };
				}
				if (!item || typeof item !== 'object') return null;
				const css = optStr(item.css ?? item.value ?? item.box_shadow);
				if (!css) return null;
				return {
					name: str(item.name ?? item.label, `Shadow ${idx + 1}`),
					kind: str(item.kind ?? item.type, 'shadow'),
					css,
					usageTags: strList(item.usage_tags ?? item.tags ?? item.usage),
				};
			})
			.filter((s): s is ShadowCard => s !== null && !/^(none|unset|initial|inherit|normal)$/i.test(s.css.trim()));
	});

	const borderCards = $derived.by(() => {
		return asArr(rawElevation.borders)
			.map((item, idx) => {
				if (typeof item === 'string') return { name: `Border ${idx + 1}`, css: item, usageTags: [] as string[] };
				if (!item || typeof item !== 'object') return null;
				const css = optStr(item.css ?? item.value ?? item.border);
				if (!css) return null;
				return {
					name: str(item.name ?? item.label, `Border ${idx + 1}`),
					css,
					usageTags: strList(item.usage_tags ?? item.tags),
				};
			})
			.filter(
				(b): b is { name: string; css: string; usageTags: string[] } =>
					b !== null && !/^(none|unset|initial|inherit|normal)$/i.test(b.css.trim()),
			);
	});

	const buttonVariants = $derived.by((): ButtonVariantCard[] => {
		const list = asArr(rawInteractions.button_variants ?? rawInteractions.buttons);
		const seen = new Set<string>();
		const out: ButtonVariantCard[] = [];
		for (let idx = 0; idx < list.length; idx += 1) {
			const b = list[idx];
			if (!b || typeof b !== 'object') continue;
			const def = asObj(b.default ?? b.default_state);
			const hov = asObj(b.hover ?? b.hover_state);
			const defBg = optStr(def.bg ?? def.background ?? def.backgroundColor ?? b.bg ?? b.background ?? b.default_bg);
			const defText = optStr(def.text ?? def.color ?? b.color ?? b.text_color ?? b.default_color);
			const defBorder = optStr(def.border ?? b.border ?? b.default_border);
			const hovBg = optStr(hov.bg ?? hov.background ?? hov.backgroundColor ?? b.hover_bg) || defBg;
			const hovText = optStr(hov.text ?? hov.color ?? b.hover_color) || defText;
			const hovBorder = optStr(hov.border ?? b.hover_border) || defBorder;
			const name = str(b.name ?? b.label ?? b.variant, `Button ${idx + 1}`);
			const label = optStr(b.label);
			const radius = optStr(b.radius ?? b.border_radius ?? b.radius_label);
			const desc = optStr(b.description ?? b.notes ?? b.summary);
			const dedupeKey = `${name}|${defBg}|${defText}|${defBorder}|${radius}`.toLowerCase();
			if (seen.has(dedupeKey)) continue;
			seen.add(dedupeKey);
			out.push({
				name,
				label: label && label.toLowerCase() !== name.toLowerCase() ? label : '',
				radius,
				description: desc,
				sizes: Array.isArray(b.sizes) ? b.sizes.join(' · ') : optStr(b.sizes ?? b.size ?? b.sizes_summary),
				defaultBg: defBg,
				defaultText: defText,
				defaultBorder: defBorder,
				hoverBg: hovBg,
				hoverText: hovText,
				hoverBorder: hovBorder,
			});
		}
		return out;
	});

	const dataDisplayPatterns = $derived.by(() => {
		const src = Array.isArray(rawDataDisplay)
			? rawDataDisplay
			: asArr(asObj(rawDataDisplay).patterns ?? asObj(rawDataDisplay).tiles ?? asObj(rawDataDisplay).cards);
		return src
			.filter((item) => item && typeof item === 'object')
			.map((item, idx) => ({
				name: str(item.name ?? item.title, `Pattern ${idx + 1}`),
				description: optStr(item.description ?? item.summary ?? item.notes),
				usageTags: strList(item.usage_tags ?? item.tags ?? item.usage),
			}));
	});

	const navTop = $derived(asObj(rawNav.top_navigation ?? rawNav));
	const navTabStates = $derived(asObj(rawNav.tabs ?? rawNav.tab_states));
	const navAnnouncement = $derived(asObj(rawNav.announcement_bar));

	const iconFamilies = $derived(asArr(rawIcons.families).filter((f) => f && typeof f === 'object'));
	const iconSamples = $derived.by(() => {
		const collected: { name: string; svg: string }[] = [];
		const pushSample = (s: unknown, fallback: string) => {
			if (typeof s === 'string' && s.includes('<svg')) {
				collected.push({ name: fallback, svg: s });
			} else if (s && typeof s === 'object') {
				const o = s as Rec;
				const svg = optStr(o.svg ?? o.markup);
				if (svg) collected.push({ name: str(o.name ?? o.label ?? o.id, fallback), svg });
			}
		};
		const rawSamples = asArr(rawIcons.samples ?? rawIcons.svgs ?? rawIcons.previews);
		rawSamples.forEach((s, idx) => pushSample(s, `Icon ${idx + 1}`));
		for (const fam of iconFamilies) {
			const groupLabel = str(fam.group ?? fam.name, 'icon');
			asArr(fam.samples).forEach((s, idx) => pushSample(s, `${groupLabel}-${idx + 1}`));
		}
		return collected;
	});

	const pageSections = $derived.by(() => {
		const src = asArr(raw.page_sections);
		if (src.length > 0) {
			return src
				.filter((sec) => sec && typeof sec === 'object')
				.map((sec, idx) => ({
					order: Number.isFinite(Number(sec.index ?? sec.order)) ? Number(sec.index ?? sec.order) : idx + 1,
					name: str(sec.heading ?? sec.name ?? sec.title ?? sec.role ?? sec.tag, `Section ${idx + 1}`),
					role: str(sec.role ?? sec.tag, 'section'),
					layoutSummary: [
						optStr(sec.layout_summary),
						optStr(sec.layout_mode),
						sec.columns ? `${sec.columns} col` : '',
						optStr(sec.bg_color) ? `bg ${sec.bg_color}` : '',
					]
						.filter(Boolean)
						.join(' · '),
					headline: optStr(sec.headline ?? sec.heading),
					subheadline: optStr(sec.subheadline ?? sec.subheading ?? sec.notes),
					components: asArr(sec.components)
						.filter((c) => c && typeof c === 'object')
						.map((c, cIdx) => ({
							type: str(c.type ?? c.kind, 'block'),
							title: str(c.title ?? c.name ?? c.label, `Component ${cIdx + 1}`),
							notes: optStr(c.notes ?? c.description),
						})),
				}));
		}
		return asArr(norm.page_sections).map((sec, idx) => ({
			order: Number.isFinite(Number(sec.order)) ? Number(sec.order) : idx + 1,
			name: str(sec.name, `Section ${idx + 1}`),
			role: str(sec.role, 'section'),
			layoutSummary: optStr(sec.notes),
			headline: '',
			subheadline: '',
			components: [] as { type: string; title: string; notes: string }[],
		}));
	});

	const rawAssets = $derived(asObj(rawMedia.website_assets ?? raw.website_assets));
	const assetImages = $derived.by(() => {
		const imgs = asArr(rawAssets.images);
		const out: { label: string; url: string | null; dims: string; kind: string; note: string }[] = [];
		const og = safeHref(rawAssets.og_image);
		if (og) out.push({ label: 'Open Graph preview', url: og, dims: '1200×630', kind: 'og_image', note: 'Social share card' });
		for (const img of imgs) {
			if (!img || typeof img !== 'object') continue;
			out.push({
				label: str(img.alt ?? img.label, 'Image'),
				url: safeHref(img.src ?? img.url),
				dims: img.width && img.height ? `${img.width}×${img.height}` : optStr(img.dimensions) || 'auto',
				kind: str(img.kind, 'image'),
				note: optStr(img.license_action),
			});
		}
		if (out.length === 0) {
			for (const a of asArr(norm.website_assets)) {
				if (!a || typeof a !== 'object') continue;
				out.push({
					label: str(a.label, 'Asset'),
					url: safeHref(a.url),
					dims: str(a.dimensions, 'auto'),
					kind: str(a.kind, 'asset'),
					note: optStr(a.license_action),
				});
			}
		}
		const seenUrls = new Set<string>();
		return out.filter((item) => {
			if (!item.url) return true;
			const key = item.url.trim().toLowerCase();
			if (seenUrls.has(key)) return false;
			seenUrls.add(key);
			return true;
		});
	});
	const assetVideos = $derived.by(() => {
		return asArr(rawAssets.videos)
			.filter((v) => v && typeof v === 'object')
			.map((v, idx) => ({
				label: str(v.label ?? v.alt, `Video ${idx + 1}`),
				url: safeHref(v.src ?? v.url),
				poster: safeHref(v.poster),
				dims: v.width && v.height ? `${v.width}×${v.height}` : 'video',
			}));
	});
	const assetSvgIllustrations = $derived.by(() => {
		return asArr(rawAssets.svg_illustrations ?? rawAssets.illustrations)
			.map((item, idx) => {
				if (typeof item === 'string') return { name: `Illustration ${idx + 1}`, svg: item };
				if (!item || typeof item !== 'object') return null;
				return { name: str(item.name ?? item.label, `Illustration ${idx + 1}`), svg: optStr(item.svg ?? item.markup) };
			})
			.filter((i): i is { name: string; svg: string } => i !== null && Boolean(svgToDataUri(i.svg)));
	});

	const rawLogos = $derived(asObj(rawMedia.logos ?? raw.logos));
	const favicons = $derived.by(() => {
		const rawFav = rawLogos.favicons ?? rawLogos.favicon;
		if (typeof rawFav === 'string') return [{ label: 'Favicon', url: safeHref(rawFav), svg: rawFav.includes('<svg') ? rawFav : '' }];
		return asArr(rawFav).map((f, idx) => {
			if (typeof f === 'string') return { label: `Favicon ${idx + 1}`, url: safeHref(f), svg: f.includes('<svg') ? f : '' };
			const obj = asObj(f);
			return { label: str(obj.label ?? obj.sizes, `Favicon ${idx + 1}`), url: safeHref(obj.src ?? obj.url), svg: optStr(obj.svg) };
		});
	});
	const primaryLogos = $derived.by(() => {
		const list: { label: string; svg: string; url: string | null }[] = [];
		const pushItem = (label: string, val: unknown) => {
			if (typeof val === 'string' && val.trim()) {
				if (val.includes('<svg')) list.push({ label, svg: val, url: null });
				else if (safeHref(val)) list.push({ label, svg: '', url: safeHref(val) });
			} else if (val && typeof val === 'object') {
				const o = asObj(val);
				const svg = optStr(o.svg ?? o.markup);
				const url = safeHref(o.src ?? o.url);
				if (svg || url) list.push({ label: str(o.label ?? o.name, label), svg, url });
			}
		};
		pushItem('Header logotype', rawLogos.header_logotype_svg ?? rawLogos.header);
		pushItem('Footer logotype', rawLogos.footer_logotype_svg ?? rawLogos.footer);
		pushItem('Primary mark', rawLogos.primary);
		return list;
	});
	const secondaryLogos = $derived.by(() => {
		return asArr(rawLogos.secondary ?? rawLogos.partner_logos)
			.map((item, idx) => {
				if (typeof item === 'string') {
					return { name: `Logo ${idx + 1}`, svg: item.includes('<svg') ? item : '', url: item.includes('<svg') ? null : safeHref(item) };
				}
				if (!item || typeof item !== 'object') return null;
				return {
					name: str(item.name ?? item.label, `Partner ${idx + 1}`),
					svg: optStr(item.svg ?? item.markup),
					url: safeHref(item.src ?? item.url),
				};
			})
			.filter((l): l is { name: string; svg: string; url: string | null } => l !== null && (Boolean(l.svg) || Boolean(l.url)));
	});

	function buildCssExport(): string {
		const lines: string[] = [`:root {`, `  /* ${brandName} (${slug}) */`];
		for (const c of colourFamilies) {
			const tokenName = c.name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'color';
			lines.push(`  --${tokenName}: ${c.hex};`);
		}
		const df = optStr(typoHighlights.display_font) || optStr(norm?.typography?.display_font);
		const bf = optStr(typoHighlights.body_font) || optStr(norm?.typography?.body_font);
		const mf = optStr(typoHighlights.mono_font) || optStr(norm?.typography?.mono_font);
		if (df) lines.push(`  --font-display: "${df}", sans-serif;`);
		if (bf) lines.push(`  --font-body: "${bf}", sans-serif;`);
		if (mf) lines.push(`  --font-mono: "${mf}", monospace;`);
		const maxW = optStr(rawLayout?.grid?.container_max_width) || optStr(norm?.layout?.container_max_width);
		if (maxW) lines.push(`  --container-max-width: ${maxW};`);
		shadowCards.slice(0, 4).forEach((s, i) => {
			const clean = sanitizeShadow(s.css);
			if (clean) lines.push(`  --shadow-${i + 1}: ${clean};`);
		});
		lines.push(`}`);
		return lines.join('\n');
	}
</script>

{#if slug}
	<dialog
		use:mountDialog
		aria-label="Reference inspector for {brandName}"
		onclose={onclose}
		onclick={(e) => {
			if (e.target === e.currentTarget) onclose();
		}}
		class="m-auto flex max-h-[92vh] w-[min(1160px,calc(100vw-0.75rem))] flex-col overflow-hidden rounded-md border border-border-strong bg-surface p-0 text-text shadow-float backdrop:bg-overlay/60 md:w-[min(1160px,calc(100vw-3rem))]"
	>
		<!-- Modal Header -->
		<header class="flex shrink-0 flex-wrap items-center justify-between gap-2.5 border-b border-border bg-bg px-4 py-3 md:px-5">
			<div class="min-w-0 flex-1">
				<div class="flex flex-wrap items-center gap-1.5 sm:gap-2">
					<h2 class="truncate text-body font-semibold text-text">{brandName}</h2>
					<Pill tone={aestheticMode === 'light' ? 'info' : 'muted'} label={aestheticMode} />
					{#if tier === 'gold'}
						<Pill tone="warn" label="Golden 10" />
					{/if}
					{#if schemaVersion === '2'}
						<Pill tone="go" label="v2" />
					{/if}
				</div>
				<p class="mt-0.5 truncate font-mono text-label text-text-3">{vertical} · {slug}</p>
			</div>

			<div class="flex shrink-0 items-center gap-1.5">
				<button
					type="button"
					onclick={() => void copyText(JSON.stringify(Object.keys(raw).length > 0 ? raw : norm, null, 2), 'json')}
					class={[
						'inline-flex h-8 items-center gap-1.5 rounded-sm border px-2.5 text-caption font-medium transition-colors',
						copiedFeedback === 'json'
							? 'border-accent bg-accent-bg text-accent'
							: 'border-border-strong bg-surface text-text hover:bg-surface-2',
					]}
				>
					{#if copiedFeedback === 'json'}
						<Check size={13} strokeWidth={2} />
						<span class="hidden sm:inline">Copied</span>
					{:else}
						<Copy size={13} strokeWidth={1.75} />
						<span class="hidden sm:inline">Copy JSON</span>
					{/if}
				</button>

				<button
					type="button"
					onclick={() => void copyText(buildCssExport(), 'css')}
					class={[
						'inline-flex h-8 items-center gap-1.5 rounded-sm border px-2.5 text-caption font-medium transition-colors',
						copiedFeedback === 'css'
							? 'border-accent bg-accent-bg text-accent'
							: 'border-border-strong bg-surface text-text hover:bg-surface-2',
					]}
				>
					{#if copiedFeedback === 'css'}
						<Check size={13} strokeWidth={2} />
						<span class="hidden sm:inline">Copied</span>
					{:else}
						<Code size={13} strokeWidth={1.75} />
						<span class="hidden sm:inline">Copy CSS</span>
					{/if}
				</button>

				{#if sourceUrl}
					<a
						href={sourceUrl}
						target="_blank"
						rel="noopener noreferrer"
						class="inline-flex h-8 items-center gap-1.5 rounded-sm border border-border-strong bg-surface px-2.5 text-caption font-medium text-text transition-colors hover:bg-surface-2"
					>
						<span class="hidden sm:inline">Visit site</span>
						<ExternalLink size={13} strokeWidth={1.75} />
					</a>
				{/if}

				<button
					type="button"
					onclick={onclose}
					aria-label="Close inspector"
					class="inline-flex size-8 items-center justify-center rounded-sm text-text-2 transition-colors hover:bg-surface-2 hover:text-text"
				>
					<X size={16} strokeWidth={1.75} />
				</button>
			</div>
		</header>

		{#if loading}
			<div class="flex flex-1 flex-col items-center justify-center gap-3 px-6 py-20 text-text-2">
				<LoaderCircle size={22} class="animate-spin text-accent" />
				<p class="text-ui">Loading reference system…</p>
			</div>
		{:else if errorMsg}
			<div class="flex flex-1 flex-col items-center justify-center gap-3 px-6 py-16 text-center">
				<CircleAlert size={24} class="text-danger" />
				<p class="max-w-sm text-ui text-text">{errorMsg}</p>
				<button
					type="button"
					onclick={() => slug && void loadDetail(slug)}
					class="inline-flex h-8.5 items-center gap-1.5 rounded-sm border border-border-strong bg-surface-2 px-3.5 text-caption font-medium text-text transition-colors hover:bg-border"
				>
					<RefreshCw size={13} />
					<span>Retry</span>
				</button>
			</div>
		{:else if detail}
			<div class="flex min-h-0 flex-1 flex-col md:flex-row">
				<!-- 16-Module Navigation -->
				<nav
					aria-label="Brand system modules"
					class="flex shrink-0 gap-1 overflow-x-auto border-b border-border bg-bg/50 px-3 py-2 md:w-52 md:flex-col md:overflow-x-visible md:overflow-y-auto md:border-r md:border-b-0 md:p-2.5"
				>
					{#each MODULES as mod (mod.key)}
						{@const ModIcon = mod.icon}
						{@const isSelected = activeModule === mod.key}
						<button
							type="button"
							onclick={() => (activeModule = mod.key)}
							class={[
								'flex shrink-0 items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-caption whitespace-nowrap transition-colors md:w-full',
								isSelected
									? 'bg-surface-2 font-medium text-text ring-1 ring-border-strong'
									: 'text-text-2 hover:bg-surface-2/60 hover:text-text',
							]}
						>
							<ModIcon size={13} strokeWidth={1.75} class={['shrink-0', isSelected ? 'text-accent' : 'text-text-3']} />
							<span>{mod.label}</span>
						</button>
					{/each}
				</nav>

				<!-- Module Canvas -->
				<div class="min-h-0 flex-1 overflow-y-auto p-4 md:p-6">
					{#if activeModule === 'overview'}
						<div class="flex flex-col gap-5">
							<div class="grid gap-4 lg:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]">
								<div class="flex flex-col gap-3 rounded-md border border-border bg-bg p-4">
									<div class="flex flex-wrap items-center gap-1.5">
										{#if pageType}<Pill tone="info" label={pageType} />{/if}
										<Pill tone="muted" label={vertical} />
										<Pill tone={aestheticMode === 'light' ? 'info' : 'muted'} label={aestheticMode} />
									</div>
									<div>
										<p class="font-mono text-label tracking-label text-text-3 uppercase">Purpose</p>
										<p class="mt-1 text-ui leading-relaxed text-text">{purpose}</p>
									</div>
									<div class="grid gap-2.5 border-t border-border pt-3 sm:grid-cols-2">
										<div>
											<p class="font-mono text-label tracking-label text-text-3 uppercase">Main CTA</p>
											<p class="mt-0.5 text-caption font-medium text-text">{mainCta || '—'}</p>
										</div>
										<div>
											<p class="font-mono text-label tracking-label text-text-3 uppercase">Extracted</p>
											<p class="mt-0.5 font-mono text-caption text-text-2">{extractedAt || '—'}</p>
										</div>
									</div>
									{#if sourceUrl}
										<a
											href={sourceUrl}
											target="_blank"
											rel="noopener noreferrer"
											class="inline-flex items-center gap-1.5 truncate font-mono text-label text-accent hover:underline"
										>
											<span class="truncate">{sourceUrl}</span>
											<ExternalLink size={11} class="shrink-0" />
										</a>
									{/if}
								</div>

								<div
									class="flex flex-col justify-between gap-4 rounded-md p-4"
									style="background-color: {tasteGround}; color: {tasteInk}; border: 1px solid {tasteBorder};"
								>
									<div class="flex flex-col gap-2">
										<div class="flex items-center justify-between gap-2">
											<span class="font-mono text-label tracking-label uppercase" style="color: {tasteMutedText};">Taste card</span>
											<span
												class="rounded-xs px-1.5 py-0.5 font-mono text-label"
												style="background-color: {tasteSurface}; color: {tasteInk}; border: 1px solid {tasteBorder};"
											>
												{aestheticMode}
											</span>
										</div>
										<h3 class="text-body font-semibold" style="color: {tasteInk};">{str(tasteCard.title, brandName)}</h3>
										{#if strList(tasteCard.numeric_rules).length > 0}
											<div class="flex flex-wrap gap-1.5 pt-1">
												{#each strList(tasteCard.numeric_rules) as rule (rule)}
													<span
														class="rounded-xs px-2 py-0.5 font-mono text-micro"
														style="background-color: {tasteSurface}; color: {tasteMutedText}; border: 1px solid {tasteBorder};"
													>
														{rule}
													</span>
												{/each}
											</div>
										{/if}
									</div>
									<div class="flex items-center justify-between gap-3 pt-2">
										<div class="flex items-center gap-1.5">
											{#each [tasteGround, tasteSurface, tasteInk, tasteAccent] as hex, i (`tc-${i}-${hex}`)}
												<span class="size-4 rounded-xs" style="background-color: {hex}; border: 1px solid {tasteBorder};" title={hex}></span>
											{/each}
										</div>
										<span
											class="inline-flex h-7 items-center rounded-sm px-3 text-caption font-medium"
											style="background-color: {tasteAccent}; color: {tasteAccentText};"
										>
											Sample action
										</span>
									</div>
								</div>
							</div>

							{#if heroUrl}
								<div class="flex flex-col gap-2">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Full hero capture (scrollable)</p>
									<div class="max-h-[420px] overflow-y-auto rounded-md border border-border bg-bg">
										<img src={heroUrl} alt="{brandName} full capture" class="block h-auto w-full" />
									</div>
								</div>
							{/if}

							{#if strList(norm?.overview?.evidence_notes).length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Evidence notes</p>
									<ul class="flex flex-col gap-1.5 text-caption text-text-2">
										{#each strList(norm?.overview?.evidence_notes) as note (note)}
											<li class="flex items-start gap-2">
												<span class="mt-1.5 size-1 shrink-0 rounded-full bg-accent"></span>
												<span>{note}</span>
											</li>
										{/each}
									</ul>
								</div>
							{/if}
						</div>

					{:else if activeModule === 'brand_identity'}
						<div class="flex flex-col gap-4">
							<div class="rounded-md border border-border bg-bg p-4">
								<div class="flex flex-wrap items-center justify-between gap-2">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Summary</p>
									{#if styleClass.contemporary_aesthetic || rawIdentity.contemporary_aesthetic}
										<Pill tone="go" label="Contemporary Aesthetic" />
									{/if}
								</div>
								<p class="mt-1.5 text-ui leading-relaxed text-text">
									{str(rawIdentity.summary, str(rawIdentity.executive_synthesis, purpose))}
								</p>
							</div>

							{#if strList(rawIdentity.keywords).length > 0 || strList(rawIdentity.copy_tone).length > 0}
								<div class="grid gap-3 sm:grid-cols-2">
									<div class="rounded-md border border-border bg-bg p-4">
										<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Keywords</p>
										<div class="flex flex-wrap gap-1.5">
											{#each strList(rawIdentity.keywords) as kw (kw)}
												<span class="rounded-full border border-border bg-surface px-2.5 py-0.5 text-label text-text">{kw}</span>
											{:else}
												<span class="text-caption text-text-3">—</span>
											{/each}
										</div>
									</div>
									<div class="rounded-md border border-border bg-bg p-4">
										<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Copy tone</p>
										<div class="flex flex-wrap gap-1.5">
											{#each strList(rawIdentity.copy_tone ?? norm?.brand_identity?.voice_tone) as tone (tone)}
												<span class="rounded-full border border-border bg-surface px-2.5 py-0.5 text-label text-text-2">{tone}</span>
											{:else}
												<span class="text-caption text-text-3">—</span>
											{/each}
										</div>
									</div>
								</div>
							{/if}

							<div class="grid gap-3 sm:grid-cols-2">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Primary style</p>
									<p class="mt-1 text-ui font-semibold text-text">
										{str(styleClass.primary, str(norm?.brand_identity?.visual_archetype, 'editorial'))}
									</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Secondary style</p>
									<p class="mt-1 text-ui font-semibold text-text">{str(styleClass.secondary)}</p>
								</div>
							</div>

							{#if styleAxes.length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-3 font-mono text-label tracking-label text-text-3 uppercase">5-axis style rationale</p>
									<div class="grid gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
										{#each styleAxes as axis (axis.label)}
											<div class="rounded-sm border border-border bg-surface p-3">
												<p class="font-mono text-micro tracking-label text-accent uppercase">{axis.label}</p>
												<p class="mt-1 text-caption leading-snug text-text-2">{axis.value}</p>
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if optStr(rawIdentity.accent_strategy)}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Accent strategy</p>
									<p class="mt-1 text-caption leading-relaxed text-text-2">{optStr(rawIdentity.accent_strategy)}</p>
								</div>
							{/if}

							<div class="grid gap-3 sm:grid-cols-2">
								{#if strList(rawIdentity.visual_highlights ?? rawIdentity.highlights).length > 0}
									<div class="rounded-md border border-border bg-bg p-4">
										<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Visual highlights</p>
										<ul class="flex flex-col gap-1.5 text-caption text-text-2">
											{#each strList(rawIdentity.visual_highlights ?? rawIdentity.highlights) as h (h)}
												<li class="flex items-start gap-2">
													<span class="mt-1.5 size-1 shrink-0 rounded-full bg-accent"></span>
													<span>{h}</span>
												</li>
											{/each}
										</ul>
									</div>
								{/if}
								{#if strList(rawIdentity.target_audience).length > 0}
									<div class="rounded-md border border-border bg-bg p-4">
										<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Target audience</p>
										<ul class="flex flex-col gap-1.5 text-caption text-text-2">
											{#each strList(rawIdentity.target_audience) as aud (aud)}
												<li class="flex items-start gap-2">
													<span class="mt-1.5 size-1 shrink-0 rounded-full bg-text-3"></span>
													<span>{aud}</span>
												</li>
											{/each}
										</ul>
									</div>
								{/if}
							</div>

							{#if optStr(rawIdentity.executive_synthesis)}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Executive synthesis</p>
									<p class="mt-1 text-caption leading-relaxed text-text-2">{optStr(rawIdentity.executive_synthesis)}</p>
								</div>
							{/if}

							{#if strList(norm?.brand_identity?.avoid_rules).length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Guardrails</p>
									<ul class="flex flex-col gap-1.5 text-caption text-text-2">
										{#each strList(norm?.brand_identity?.avoid_rules) as rule (rule)}
											<li class="flex items-start gap-2">
												<span class="mt-1.5 size-1 shrink-0 rounded-full bg-danger"></span>
												<span>{rule}</span>
											</li>
										{/each}
									</ul>
								</div>
							{/if}
						</div>

					{:else if activeModule === 'colours'}
						<div class="flex flex-col gap-5">
							<div class="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border bg-bg px-4 py-3">
								<span class="font-mono text-label tracking-label text-text-3 uppercase">Color ratio rule</span>
								<span class="font-mono text-caption text-text">{str(rawColours.ratio_rule, str(norm?.colours?.ratio_rule, '60% ground · 30% surface/ink · 10% accent'))}</span>
							</div>

							{#if baselineColours.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Baseline families</p>
									<div class="grid gap-3 sm:grid-cols-2">
										{#each baselineColours as fam, i (`b-${fam.name}-${i}`)}
											<div class="flex flex-col gap-3 rounded-md border border-border bg-bg p-3.5">
												<div class="flex items-start gap-3">
													<button
														type="button"
														onclick={() => void copySwatch(fam.hex)}
														title="Copy {fam.hex}"
														class="size-[46px] shrink-0 rounded-sm border border-border-strong"
														style="background-color: {sanitizeColor(fam.hex)};"
													></button>
													<div class="min-w-0 flex-1">
														<div class="flex flex-wrap items-center justify-between gap-1.5">
															<span class="truncate text-caption font-semibold capitalize text-text">{fam.name}</span>
															<Pill tone="muted" label={fam.category} />
														</div>
														<button
															type="button"
															onclick={() => void copySwatch(fam.hex)}
															class="mt-0.5 font-mono text-label text-text-2 hover:text-accent"
														>
															{copiedColor === fam.hex ? 'Copied!' : fam.hex}
														</button>
														{#if fam.usage}
															<p class="mt-1 text-label leading-snug text-text-3">{fam.usage}</p>
														{/if}
													</div>
												</div>
												{#if fam.shades.length > 0}
													<div class="flex overflow-hidden rounded-xs border border-border">
														{#each fam.shades as shade, si (`sh-${si}-${shade}`)}
															<button
																type="button"
																onclick={() => void copySwatch(shade)}
																title={shade}
																class="h-5 flex-1 transition-opacity hover:opacity-80"
																style="background-color: {sanitizeColor(shade)};"
															></button>
														{/each}
													</div>
												{/if}
												{#if fam.vars.length > 0}
													<div class="flex flex-wrap gap-1">
														{#each fam.vars as cssVar (cssVar)}
															<span class="rounded-xs border border-border bg-surface px-1.5 py-0.5 font-mono text-micro text-text-3">{cssVar}</span>
														{/each}
													</div>
												{/if}
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if secondaryColours.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Secondary families</p>
									<div class="grid gap-3 sm:grid-cols-2">
										{#each secondaryColours as fam, i (`s-${fam.name}-${i}`)}
											<div class="flex flex-col gap-3 rounded-md border border-border bg-bg p-3.5">
												<div class="flex items-start gap-3">
													<button
														type="button"
														onclick={() => void copySwatch(fam.hex)}
														title="Copy {fam.hex}"
														class="size-[46px] shrink-0 rounded-sm border border-border-strong"
														style="background-color: {sanitizeColor(fam.hex)};"
													></button>
													<div class="min-w-0 flex-1">
														<div class="flex flex-wrap items-center justify-between gap-1.5">
															<span class="truncate text-caption font-semibold capitalize text-text">{fam.name}</span>
															<Pill tone="info" label={fam.category} />
														</div>
														<button
															type="button"
															onclick={() => void copySwatch(fam.hex)}
															class="mt-0.5 font-mono text-label text-text-2 hover:text-accent"
														>
															{copiedColor === fam.hex ? 'Copied!' : fam.hex}
														</button>
														{#if fam.usage}
															<p class="mt-1 text-label leading-snug text-text-3">{fam.usage}</p>
														{/if}
													</div>
												</div>
												{#if fam.shades.length > 0}
													<div class="flex overflow-hidden rounded-xs border border-border">
														{#each fam.shades as shade, si (`ssh-${si}-${shade}`)}
															<button
																type="button"
																onclick={() => void copySwatch(shade)}
																title={shade}
																class="h-5 flex-1 transition-opacity hover:opacity-80"
																style="background-color: {sanitizeColor(shade)};"
															></button>
														{/each}
													</div>
												{/if}
												{#if fam.vars.length > 0}
													<div class="flex flex-wrap gap-1">
														{#each fam.vars as cssVar (cssVar)}
															<span class="rounded-xs border border-border bg-surface px-1.5 py-0.5 font-mono text-micro text-text-3">{cssVar}</span>
														{/each}
													</div>
												{/if}
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if colourFamilies.length === 0}
								<p class="rounded-md border border-border bg-bg p-6 text-center text-caption text-text-3">No measured colour tokens for this reference yet.</p>
							{/if}

							{#if strList(rawColours.insights).length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Insights</p>
									<ul class="flex flex-col gap-1.5 text-caption text-text-2">
										{#each strList(rawColours.insights) as ins (ins)}
											<li class="flex items-start gap-2">
												<span class="mt-1.5 size-1 shrink-0 rounded-full bg-accent"></span>
												<span>{ins}</span>
											</li>
										{/each}
									</ul>
								</div>
							{/if}
						</div>

					{:else if activeModule === 'typography'}
						<div class="flex flex-col gap-5">
							<div class="grid gap-3 sm:grid-cols-3">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Display</p>
									<p class="mt-1 text-ui font-semibold text-text">{str(typoHighlights.display_font, str(norm?.typography?.display_font))}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Body</p>
									<p class="mt-1 text-ui font-semibold text-text">{str(typoHighlights.body_font, str(norm?.typography?.body_font))}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Mono</p>
									<p class="mt-1 font-mono text-ui text-text">{str(typoHighlights.mono_font, str(norm?.typography?.mono_font))}</p>
								</div>
							</div>

							{#if hasV2Typo}
								{#each typoGroups as grp (grp.key)}
									{#if grp.items.length > 0}
										<div class="flex flex-col gap-2.5">
											<p class="font-mono text-label tracking-label text-text-3 uppercase">{grp.label}</p>
											<div class="grid gap-3 sm:grid-cols-2">
												{#each grp.items as item, idx (`${grp.key}-${idx}`)}
													<div class="flex flex-col gap-2 rounded-md border border-border bg-bg p-3.5">
														<div class="flex items-center justify-between gap-2">
															<span class="font-mono text-label font-semibold text-accent uppercase">{item.role}</span>
															<span class="font-mono text-micro text-text-3 tabular-nums">
																{item.size} / {item.weight} / {item.lineHeight}
															</span>
														</div>
														{#if item.sample}
															<p class="truncate text-ui text-text">{item.sample}</p>
														{/if}
														{#if item.fontStack}
															<div class="overflow-x-auto rounded-xs border border-border bg-surface px-2.5 py-1.5 font-mono text-micro text-text-2">
																{item.fontStack}
															</div>
														{/if}
													</div>
												{/each}
											</div>
										</div>
									{/if}
								{/each}
							{:else if strList(norm?.typography?.scale_steps).length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Measured scale</p>
									<ul class="flex flex-col gap-1.5 font-mono text-caption text-text">
										{#each strList(norm?.typography?.scale_steps) as step (step)}
											<li class="rounded-xs border border-border bg-surface px-2.5 py-1.5">{step}</li>
										{/each}
									</ul>
								</div>
							{/if}

							{#if optStr(norm?.typography?.open_license_swap)}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Open-license pairing</p>
									<p class="mt-1 text-caption text-text-2">{optStr(norm?.typography?.open_license_swap)}</p>
								</div>
							{/if}

							{#if strList(rawTypo.insights).length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Insights</p>
									<ul class="flex flex-col gap-1.5 text-caption text-text-2">
										{#each strList(rawTypo.insights) as ins (ins)}
											<li class="flex items-start gap-2">
												<span class="mt-1.5 size-1 shrink-0 rounded-full bg-accent"></span>
												<span>{ins}</span>
											</li>
										{/each}
									</ul>
								</div>
							{/if}
						</div>

					{:else if activeModule === 'surfaces'}
						<div class="flex flex-col gap-5">
							{#if strList(rawSurfaces.textures ?? rawSurfaces.texture_style).length > 0}
								<div class="flex flex-col gap-2">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Textures</p>
									<div class="flex flex-wrap gap-1.5">
										{#each strList(rawSurfaces.textures ?? rawSurfaces.texture_style) as tex (tex)}
											<span class="rounded-full border border-border bg-bg px-2.5 py-0.5 text-label text-text">{tex}</span>
										{/each}
									</div>
								</div>
							{/if}

							{#if surfaceSolids.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Solid surfaces</p>
									<div class="grid gap-3 sm:grid-cols-2">
										{#each surfaceSolids as solid, idx (`solid-${idx}`)}
											<div class="flex items-start gap-3 rounded-md border border-border bg-bg p-3.5">
												<span
													class="size-10 shrink-0 rounded-sm border border-border-strong"
													style="background-color: {sanitizeColor(solid.color)};"
												></span>
												<div class="min-w-0 flex-1">
													<div class="flex items-center justify-between gap-2">
														<span class="truncate text-caption font-semibold text-text">{solid.name}</span>
														<code class="font-mono text-micro text-text-3">{solid.color || '—'}</code>
													</div>
													{#if solid.notes}<p class="mt-0.5 text-label text-text-3">{solid.notes}</p>{/if}
													{#if solid.usageTags.length > 0}
														<div class="mt-1.5 flex flex-wrap gap-1">
															{#each solid.usageTags as tag (tag)}
																<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-2">{tag}</span>
															{/each}
														</div>
													{/if}
												</div>
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if surfaceGradients.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Gradients</p>
									<div class="flex flex-col gap-3">
										{#each surfaceGradients as grad, idx (`grad-${idx}`)}
											{@const safeBg = sanitizeGradient(grad.css)}
											<div class="overflow-hidden rounded-md border border-border bg-bg">
												{#if safeBg}
													<div class="h-20 w-full border-b border-border" style="background: {safeBg};"></div>
												{/if}
												<div class="flex flex-col gap-2 p-3">
													<div class="flex flex-wrap items-center justify-between gap-2">
														<span class="text-caption font-semibold text-text">{grad.name}</span>
														{#if grad.usageTags.length > 0}
															<div class="flex flex-wrap gap-1">
																{#each grad.usageTags as tag (tag)}
																	<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-2">{tag}</span>
																{/each}
															</div>
														{/if}
													</div>
													<code class="overflow-x-auto rounded-xs border border-border bg-surface px-2.5 py-1.5 font-mono text-micro text-text-2">
														{grad.css}
													</code>
												</div>
											</div>
										{/each}
									</div>
								</div>
							{/if}

							<div class="grid gap-3 sm:grid-cols-2">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Border style</p>
									<p class="mt-1 text-ui text-text">{str(norm?.surfaces?.border_style)}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Radius scale</p>
									<div class="mt-2 flex flex-wrap gap-1.5">
										{#each strList(norm?.surfaces?.radius_scale) as r (r)}
											<span class="rounded-xs border border-border bg-surface px-2 py-0.5 font-mono text-label text-text-2">{r}</span>
										{:else}
											<span class="text-caption text-text-3">—</span>
										{/each}
									</div>
								</div>
							</div>

							{#if strList(rawSurfaces.highlights).length > 0 || optStr(norm?.surfaces?.material_notes)}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Highlights & material notes</p>
									{#if strList(rawSurfaces.highlights).length > 0}
										<ul class="flex flex-col gap-1.5 text-caption text-text-2">
											{#each strList(rawSurfaces.highlights) as h (h)}
												<li class="flex items-start gap-2">
													<span class="mt-1.5 size-1 shrink-0 rounded-full bg-accent"></span>
													<span>{h}</span>
												</li>
											{/each}
										</ul>
									{:else}
										<p class="text-caption leading-relaxed text-text-2">{str(norm?.surfaces?.material_notes)}</p>
									{/if}
								</div>
							{/if}
						</div>

					{:else if activeModule === 'layout'}
						{@const grid = asObj(rawLayout.grid)}
						<div class="flex flex-col gap-4">
							{#if strList(rawLayout.classification ?? norm?.layout?.grid_system).length > 0}
								<div class="flex flex-wrap gap-1.5">
									{#each strList(rawLayout.classification ?? norm?.layout?.grid_system) as cls (cls)}
										<Pill tone="info" label={cls} />
									{/each}
								</div>
							{/if}

							<div class="grid gap-3 sm:grid-cols-3">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Columns</p>
									<p class="mt-1 font-mono text-ui text-text">{str(grid.max_columns ?? grid.columns, str(norm?.layout?.column_proportions))}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Gutter</p>
									<p class="mt-1 font-mono text-ui text-text">{str(grid.gutter ?? grid.gap, str(norm?.layout?.spacing_rhythm))}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Max width</p>
									<p class="mt-1 font-mono text-ui text-text">{str(grid.container_max_width ?? grid.max_width, str(norm?.layout?.container_max_width))}</p>
								</div>
							</div>

							{#if layoutBreakpoints.length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2.5 font-mono text-label tracking-label text-text-3 uppercase">Breakpoints</p>
									<div class="flex flex-col divide-y divide-border">
										{#each layoutBreakpoints as bp, idx (`${bp.name}-${bp.width}-${idx}`)}
											<div class="flex flex-wrap items-center justify-between gap-2 py-2 text-caption">
												<span class="font-mono font-semibold capitalize text-text">{bp.name}</span>
												<span class="font-mono text-label text-text-2 tabular-nums">{bp.width}{bp.columns ? ` · ${bp.columns} col` : ''}</span>
												{#if bp.notes}
													<span class="w-full text-label text-text-3 sm:w-auto">{bp.notes}</span>
												{/if}
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if optStr(rawLayout.section_separation ?? norm?.layout?.spacing_rhythm)}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Section separation</p>
									<p class="mt-1 text-caption text-text-2">{optStr(rawLayout.section_separation ?? norm?.layout?.spacing_rhythm)}</p>
								</div>
							{/if}

							{#if optStr(rawLayout.layout_template ?? rawLayout.wireframe ?? rawLayout.ascii_wireframe)}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Annotated wireframe</p>
									<pre class="overflow-x-auto rounded-sm border border-border bg-surface p-3 font-mono text-label leading-snug text-text-2">{optStr(rawLayout.layout_template ?? rawLayout.wireframe ?? rawLayout.ascii_wireframe)}</pre>
								</div>
							{/if}
						</div>

					{:else if activeModule === 'elevation'}
						<div class="flex flex-col gap-5">
							{#if shadowCards.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Shadows</p>
									<div class="grid gap-3 sm:grid-cols-2">
										{#each shadowCards as card, idx (`shc-${idx}`)}
											{@const safeSh = sanitizeShadow(card.css)}
											<div class="flex items-start gap-3.5 rounded-md border border-border bg-bg p-3.5">
												<div class="flex size-[62px] shrink-0 items-center justify-center rounded-sm border border-border bg-surface-2">
													<div
														class="size-9 rounded-xs border border-border-strong bg-surface"
														style={safeSh ? `box-shadow: ${safeSh};` : ''}
													></div>
												</div>
												<div class="min-w-0 flex-1">
													<div class="flex flex-wrap items-center justify-between gap-1.5">
														<span class="truncate text-caption font-semibold text-text">{card.name}</span>
														<Pill tone="muted" label={card.kind} />
													</div>
													{#if card.usageTags.length > 0}
														<div class="mt-1 flex flex-wrap gap-1">
															{#each card.usageTags as tag (tag)}
																<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-2">{tag}</span>
															{/each}
														</div>
													{/if}
													<code class="mt-1.5 block overflow-x-auto font-mono text-micro text-text-3">{card.css}</code>
												</div>
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if borderCards.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Borders</p>
									<div class="grid gap-3 sm:grid-cols-2">
										{#each borderCards as b, idx (`brd-${idx}`)}
											{@const safeBrd = sanitizeBorderCss(b.css)}
											<div class="flex flex-col gap-2 rounded-md border border-border bg-bg p-3.5">
												<div class="flex items-center justify-between gap-2">
													<span class="text-caption font-semibold text-text">{b.name}</span>
													{#if b.usageTags[0]}
														<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-2">{b.usageTags[0]}</span>
													{/if}
												</div>
												<div class="h-8 w-full rounded-sm bg-surface" style={safeBrd ? `border: ${safeBrd};` : 'border: 1px dashed var(--color-border-strong);'}></div>
												<code class="overflow-x-auto font-mono text-micro text-text-3">{b.css}</code>
											</div>
										{/each}
									</div>
								</div>
							{/if}

							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Shadow strategy</p>
								<p class="mt-1 text-ui text-text">{str(rawElevation.shadow_strategy, str(norm?.elevation?.shadow_strategy))}</p>
							</div>
							{#if shadowCards.length === 0 && strList(norm?.elevation?.layering_stack).length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Layering stack</p>
									<ul class="flex flex-col gap-1.5 font-mono text-caption text-text-2">
										{#each strList(norm?.elevation?.layering_stack) as item (item)}
											<li class="rounded-xs border border-border bg-surface px-2.5 py-1.5">{item}</li>
										{/each}
									</ul>
								</div>
							{/if}
						</div>

					{:else if activeModule === 'interactions'}
						{@const btnGroup = asObj(rawInteractions.button_group)}
						{@const links = asObj(rawInteractions.links)}
						<div class="flex flex-col gap-5">
							{#if buttonVariants.length > 0}
								<div class="grid gap-3 sm:grid-cols-2">
									{#each buttonVariants as btn, idx (`btnv-${idx}`)}
										{@const rawDefBg = sanitizeColor(btn.defaultBg, 'transparent')}
										{@const rawHovBg = sanitizeColor(btn.hoverBg, rawDefBg)}
										{@const defText = rawDefBg === 'transparent' ? readableText(tasteGround, btn.defaultText) : readableText(rawDefBg, btn.defaultText)}
										{@const defBorder = rawDefBg === 'transparent' ? readableBorder(tasteGround, btn.defaultBorder) : readableBorder(rawDefBg, btn.defaultBorder)}
										{@const hovText = rawHovBg === 'transparent' ? readableText(tasteGround, btn.hoverText) : readableText(rawHovBg, btn.hoverText)}
										{@const hovBorder = rawHovBg === 'transparent' ? readableBorder(tasteGround, btn.hoverBorder) : readableBorder(rawHovBg, btn.hoverBorder)}
										<div class="flex flex-col gap-2.5 rounded-md border border-border bg-bg p-4">
											<div class="flex flex-wrap items-center justify-between gap-2">
												<div class="flex min-w-0 flex-wrap items-center gap-1.5">
													<span class="text-caption font-semibold text-text">{btn.name}</span>
													{#if btn.label}
														<span class="max-w-[200px] truncate rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-3">{btn.label}</span>
													{/if}
												</div>
												{#if btn.radius}
													<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-3">{btn.radius}</span>
												{/if}
											</div>
											{#if btn.description}
												<p class="text-label text-text-2">{btn.description}</p>
											{/if}
											<div
												class="flex flex-wrap items-center gap-2 rounded-sm p-2.5"
												style="background-color: {tasteGround}; border: 1px solid {tasteBorder};"
											>
												<span
													class="inline-flex h-8 items-center rounded-sm px-3 text-caption font-medium"
													style="background-color: {rawDefBg}; color: {defText}; border: 1px solid {defBorder};"
												>
													Default
												</span>
												<span
													class="inline-flex h-8 items-center rounded-sm px-3 text-caption font-medium"
													style="background-color: {rawHovBg}; color: {hovText}; border: 1px solid {hovBorder};"
												>
													Hover
												</span>
												{#if btn.sizes}
													<span class="ml-auto rounded-xs border border-border bg-surface px-1.5 py-0.5 font-mono text-micro text-text-3 uppercase">
														SIZES {btn.sizes}
													</span>
												{/if}
											</div>
										</div>
									{/each}
								</div>
							{/if}

							<div class="grid gap-3 sm:grid-cols-2">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Button group spacing</p>
									<p class="mt-1 font-mono text-caption text-text">
										{str(btnGroup.spacing ?? btnGroup.gap, str(btnGroup.primary_radius, '—'))}
									</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Link decoration</p>
									<p class="mt-1 text-caption text-text">
										{str(links.decoration ?? links.hover_feedback, str(norm?.interactions?.focus_style))}
									</p>
								</div>
							</div>

							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Focus & hover feedback</p>
								<p class="mt-1 text-ui text-text">{str(norm?.interactions?.focus_style)}</p>
							</div>
						</div>

					{:else if activeModule === 'structure'}
						{@const accordion = rawStructure.accordions ?? rawStructure.accordion}
						{@const dividers = asArr(rawStructure.dividers)}
						<div class="flex flex-col gap-4">
							{#if accordion}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Accordion behavior</p>
									{#if typeof accordion === 'string'}
										<p class="mt-1 text-caption text-text-2">{accordion}</p>
									{:else}
										<div class="mt-2 grid gap-2 sm:grid-cols-2">
											{#each Object.entries(asObj(accordion)) as [k, v] (k)}
												<div class="rounded-xs border border-border bg-surface p-2.5">
													<p class="font-mono text-micro text-text-3 uppercase">{k.replace(/_/g, ' ')}</p>
													<p class="mt-0.5 text-caption text-text">{str(v)}</p>
												</div>
											{/each}
										</div>
									{/if}
								</div>
							{/if}

							{#if dividers.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Dividers</p>
									<div class="grid gap-3 sm:grid-cols-2">
										{#each dividers as div, idx (`div-${idx}`)}
											{@const divCss = typeof div === 'string' ? div : optStr(div?.css ?? div?.color ?? div?.value)}
											{@const divName = typeof div === 'object' ? str(div?.name ?? div?.role, `Divider ${idx + 1}`) : `Divider ${idx + 1}`}
											<div class="flex flex-col gap-2 rounded-md border border-border bg-bg p-3.5">
												<span class="text-caption font-semibold text-text">{divName}</span>
												<div class="h-px w-full bg-border-strong" style={divCss && sanitizeColor(divCss, '') !== 'transparent' ? `background-color: ${sanitizeColor(divCss)};` : ''}></div>
												<code class="font-mono text-micro text-text-3">{divCss || '1px solid'}</code>
											</div>
										{/each}
									</div>
								</div>
							{/if}

							<div class="grid gap-3 sm:grid-cols-2">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Landmarks</p>
									<div class="flex flex-wrap gap-1.5">
										{#each strList(norm?.structure?.landmarks) as l, idx (`lm-${idx}-${l}`)}
											<span class="rounded-xs border border-border bg-surface px-2 py-0.5 font-mono text-label text-text">{l}</span>
										{:else}
											<span class="text-caption text-text-3">—</span>
										{/each}
									</div>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Heading hierarchy</p>
									<ul class="flex flex-col gap-1 font-mono text-caption text-text-2">
										{#each strList(norm?.structure?.heading_hierarchy) as h, idx (`hh-${idx}-${h}`)}
											<li>{h}</li>
										{:else}
											<li class="text-text-3">—</li>
										{/each}
									</ul>
								</div>
							</div>
						</div>

					{:else if activeModule === 'data_display'}
						<div class="flex flex-col gap-4">
							{#if dataDisplayPatterns.length > 0}
								<div class="grid gap-3 sm:grid-cols-2">
									{#each dataDisplayPatterns as pat, idx (`dd-${idx}`)}
										<div class="flex flex-col gap-2 rounded-md border border-border bg-bg p-4">
											<span class="text-ui font-semibold text-text">{pat.name}</span>
											{#if pat.description}
												<p class="text-caption leading-relaxed text-text-2">{pat.description}</p>
											{/if}
											{#if pat.usageTags.length > 0}
												<div class="mt-auto flex flex-wrap gap-1 pt-1">
													{#each pat.usageTags as tag (tag)}
														<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-2">{tag}</span>
													{/each}
												</div>
											{/if}
										</div>
									{/each}
								</div>
							{:else}
								<p class="rounded-md border border-border bg-bg p-6 text-center text-caption text-text-3">
									No data display patterns extracted for this reference yet.
								</p>
							{/if}
						</div>

					{:else if activeModule === 'motion_design'}
						{@const globalPatterns = asArr(rawMotion.global_patterns)}
						{@const animations = asArr(rawMotion.animations ?? rawMotion.named_animations)}
						<div class="flex flex-col gap-4">
							{#if globalPatterns.length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Global patterns</p>
									<div class="flex flex-wrap gap-1.5">
										{#each globalPatterns as pat, idx (`mp-${idx}`)}
											{@const label = typeof pat === 'string' ? pat : [optStr(pat?.property), optStr(pat?.duration), optStr(pat?.easing)].filter(Boolean).join(' · ')}
											{#if label}
												<span class="rounded-xs border border-border bg-surface px-2 py-0.5 font-mono text-micro text-text-2">{label}</span>
											{/if}
										{/each}
									</div>
								</div>
							{/if}

							{#if animations.length > 0}
								<div class="grid gap-3 sm:grid-cols-2">
									{#each animations as anim, idx (`anim-${idx}`)}
										<div class="flex flex-col gap-1.5 rounded-md border border-border bg-bg p-4">
											<div class="flex flex-wrap items-center justify-between gap-2">
												<span class="text-caption font-semibold text-text">{str(anim?.name, `Animation ${idx + 1}`)}</span>
												<span class="font-mono text-micro text-accent">{[optStr(anim?.duration), optStr(anim?.easing)].filter(Boolean).join(' · ') || 'css'}</span>
											</div>
											{#if optStr(anim?.summary ?? anim?.description)}
												<p class="text-label text-text-2">{optStr(anim?.summary ?? anim?.description)}</p>
											{/if}
										</div>
									{/each}
								</div>
							{/if}

							<div class="grid gap-3 sm:grid-cols-2">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">On load</p>
									<p class="mt-1 font-mono text-caption text-text">{str(norm?.motion_design?.on_load)}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Hover</p>
									<p class="mt-1 font-mono text-caption text-text">{str(norm?.motion_design?.hover)}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Press</p>
									<p class="mt-1 font-mono text-caption text-text">{str(norm?.motion_design?.press)}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Easing curve</p>
									<p class="mt-1 font-mono text-caption text-text">{str(norm?.motion_design?.easing_curve)}</p>
								</div>
							</div>

							{#if strList(rawMotion.insights).length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Insights</p>
									<ul class="flex flex-col gap-1.5 text-caption text-text-2">
										{#each strList(rawMotion.insights) as ins (ins)}
											<li class="flex items-start gap-2">
												<span class="mt-1.5 size-1 shrink-0 rounded-full bg-accent"></span>
												<span>{ins}</span>
											</li>
										{/each}
									</ul>
								</div>
							{/if}
						</div>

					{:else if activeModule === 'navigation'}
						<div class="flex flex-col gap-4">
							<div class="grid gap-3 sm:grid-cols-3">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Position</p>
									<p class="mt-1 text-ui capitalize text-text">{str(navTop.position ?? norm?.navigation?.pattern)}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Height</p>
									<p class="mt-1 font-mono text-ui text-text">{str(navTop.height)}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Background</p>
									<div class="mt-1 flex items-center gap-2">
										{#if optStr(navTop.bg ?? navTop.background)}
											<span class="size-4 shrink-0 rounded-xs border border-border-strong" style="background-color: {sanitizeColor(navTop.bg ?? navTop.background)};"></span>
										{/if}
										<span class="truncate font-mono text-caption text-text">{str(navTop.bg ?? navTop.background)}</span>
									</div>
								</div>
							</div>

							{#if Object.keys(navTabStates).length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2.5 font-mono text-label tracking-label text-text-3 uppercase">Tab button states</p>
									<div class="grid gap-2.5 sm:grid-cols-3">
										{#each ['default', 'active', 'hover'] as stateKey (stateKey)}
											{@const stateVal = navTabStates[stateKey]}
											<div class="rounded-sm border border-border bg-surface p-3">
												<p class="font-mono text-micro text-accent uppercase">{stateKey}</p>
												{#if typeof stateVal === 'string'}
													<p class="mt-1 text-caption text-text-2">{stateVal}</p>
												{:else if stateVal && typeof stateVal === 'object'}
													{@const sv = asObj(stateVal)}
													{@const bg = sanitizeColor(sv.bg ?? sv.background, 'transparent')}
													<div class="mt-2 flex items-center gap-2">
														<span
															class="inline-flex h-7 items-center rounded-xs px-2.5 text-label font-medium"
															style="background-color: {bg}; color: {readableText(bg, sv.color ?? sv.text)}; border: 1px solid {readableBorder(bg, sv.border)};"
														>
															Tab
														</span>
													</div>
												{:else}
													<p class="mt-1 text-caption text-text-3">—</p>
												{/if}
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if Object.keys(navAnnouncement).length > 0}
								{@const abBg = sanitizeColor(navAnnouncement.bg ?? navAnnouncement.background, 'transparent')}
								{@const abText = readableText(abBg, navAnnouncement.color ?? navAnnouncement.text)}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Announcement bar</p>
									<div
										class="flex flex-wrap items-center justify-between gap-2 rounded-sm px-3 py-2 text-caption font-medium"
										style="background-color: {abBg}; color: {abText}; border: 1px solid {readableBorder(abBg)};"
									>
										<span>{str(navAnnouncement.text ?? navAnnouncement.sample, 'Announcement bar preview')}</span>
										<code class="font-mono text-micro opacity-80">{optStr(navAnnouncement.bg ?? navAnnouncement.background)}</code>
									</div>
								</div>
							{/if}

							<div class="grid gap-3 sm:grid-cols-2">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Items</p>
									<p class="mt-1 text-caption text-text">{strList(norm?.navigation?.items).join(', ') || '—'}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Mobile pattern</p>
									<p class="mt-1 text-caption text-text">{str(norm?.navigation?.mobile_pattern)}</p>
								</div>
							</div>
						</div>

					{:else if activeModule === 'icons'}
						<div class="flex flex-col gap-5">
							<div class="grid gap-3 sm:grid-cols-3">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Library</p>
									<p class="mt-1 text-ui text-text">{str(rawIcons.library, str(norm?.icons?.library))}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Stroke weight</p>
									<p class="mt-1 font-mono text-ui text-text">{str(rawIcons.stroke_weight, str(norm?.icons?.stroke_weight))}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Sizing rule</p>
									<p class="mt-1 font-mono text-ui text-text">{str(rawIcons.sizing_rule, str(norm?.icons?.sizing_rule))}</p>
								</div>
							</div>

							{#if iconFamilies.length > 0}
								<div class="grid gap-3 sm:grid-cols-2">
									{#each iconFamilies as fam, idx (`icf-${idx}`)}
										{@const famSamples = asArr(fam.samples).map((s, si) => ({
											name: typeof s === 'object' ? str((s as Rec).id ?? (s as Rec).name, `icon-${si + 1}`) : `icon-${si + 1}`,
											uri: svgToDataUri(typeof s === 'string' ? s : (s as Rec)?.svg ?? (s as Rec)?.markup),
										})).filter((item) => item.uri)}
										<div class="flex flex-col gap-2 rounded-md border border-border bg-bg p-4">
											<div class="flex flex-wrap items-center justify-between gap-2">
												<span class="text-caption font-semibold capitalize text-text">{str(fam.group ?? fam.name, `Family ${idx + 1}`)}</span>
												<Pill tone="muted" label={str(fam.format, fam.count ? `${fam.count} SVG` : 'SVG')} />
											</div>
											<p class="font-mono text-micro text-text-3">{[optStr(fam.style), optStr(fam.sizes)].filter(Boolean).join(' · ') || '—'}</p>
											{#if famSamples.length > 0}
												<div class="flex flex-wrap items-center gap-2 pt-1">
													{#each famSamples.slice(0, 6) as fs, fsi (`fs-${idx}-${fsi}`)}
														{@const fk = `fam-${idx}-${fsi}`}
														<span class="flex size-8 items-center justify-center rounded-xs border border-border bg-surface p-1.5" title={fs.name}>
															{#if failedSvgKeys[fk]}
																<Shapes size={14} class="text-text-3" />
															{:else}
																<img
																	src={fs.uri}
																	alt={fs.name}
																	onerror={() => (failedSvgKeys = { ...failedSvgKeys, [fk]: true })}
																	class="size-4 object-contain"
																/>
															{/if}
														</span>
													{/each}
												</div>
											{/if}
											{#if optStr(fam.when_to_use)}
												<p class="mt-0.5 text-label text-text-2">{optStr(fam.when_to_use)}</p>
											{/if}
										</div>
									{/each}
								</div>
							{/if}

							{#if iconSamples.length > 0}
								<div class="flex flex-col gap-2">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Inline SVG previews</p>
									<div class="grid grid-cols-3 gap-2.5 sm:grid-cols-6">
										{#each iconSamples as sample, idx (`ics-${idx}`)}
											{@const uri = svgToDataUri(sample.svg)}
											{@const sk = `ics-${idx}`}
											<div class="flex flex-col items-center gap-1.5 rounded-md border border-border bg-bg p-3">
												{#if uri && !failedSvgKeys[sk]}
													<img
														src={uri}
														alt={sample.name}
														onerror={() => (failedSvgKeys = { ...failedSvgKeys, [sk]: true })}
														class="size-6 object-contain"
													/>
												{:else}
													<Shapes size={18} class="text-text-3" />
												{/if}
												<span class="w-full truncate text-center font-mono text-micro text-text-3">{sample.name}</span>
											</div>
										{/each}
									</div>
								</div>
							{/if}
						</div>

					{:else if activeModule === 'page_sections'}
						{#if pageSections.length > 0}
							<ol class="flex flex-col gap-3">
								{#each pageSections as sec, idx (`sec-${sec.order}-${idx}`)}
									<li class="flex flex-col gap-3 rounded-md border border-border bg-bg p-4">
										<div class="flex items-start gap-3">
											<span class="flex size-6 shrink-0 items-center justify-center rounded-xs bg-surface-2 font-mono text-label font-semibold text-text tabular-nums">
												{sec.order}
											</span>
											<div class="min-w-0 flex-1">
												<div class="flex flex-wrap items-center gap-2">
													<span class="text-ui font-semibold text-text">{sec.name}</span>
													<Pill tone="muted" label={sec.role} />
													{#if sec.layoutSummary}
														<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-2">{sec.layoutSummary}</span>
													{/if}
												</div>
												{#if sec.headline && sec.headline !== sec.name}
													<p class="mt-1 text-caption font-medium text-text">{sec.headline}</p>
												{/if}
												{#if sec.subheadline}
													<p class="mt-0.5 text-caption text-text-3">{sec.subheadline}</p>
												{/if}
											</div>
										</div>

										{#if sec.components.length > 0}
											<div class="border-t border-border pt-2.5">
												<p class="mb-2 font-mono text-micro tracking-label text-text-3 uppercase">Components</p>
												<div class="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
													{#each sec.components as comp, cIdx (`comp-${cIdx}`)}
														<div class="flex flex-col gap-1 rounded-sm border border-border bg-surface p-2.5">
															<span class="w-fit rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-accent">{comp.type}</span>
															<p class="text-caption font-medium text-text">{comp.title}</p>
															{#if comp.notes}
																<p class="text-label text-text-3">{comp.notes}</p>
															{/if}
														</div>
													{/each}
												</div>
											</div>
										{/if}
									</li>
								{/each}
							</ol>
						{:else}
							<p class="rounded-md border border-border bg-bg p-6 text-center text-caption text-text-3">No page sections extracted yet.</p>
						{/if}

					{:else if activeModule === 'website_assets'}
						<div class="flex flex-col gap-5">
							{#if assetImages.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Images & posters</p>
									<div class="grid gap-3 sm:grid-cols-2">
										{#each assetImages as asset, idx (`img-${idx}`)}
											<div class="flex flex-col overflow-hidden rounded-md border border-border bg-bg">
												{#if asset.url}
													<a href={asset.url} target="_blank" rel="noopener noreferrer" class="flex aspect-[16/9] items-center justify-center overflow-hidden border-b border-border bg-surface">
														{#if failedAssetUrls[asset.url]}
															<div class="flex flex-col items-center gap-1 text-text-3">
																<ImageIcon size={20} />
																<span class="font-mono text-micro">Preview blocked by host</span>
															</div>
														{:else}
															<img
																src={asset.url}
																alt={asset.label}
																loading="lazy"
																referrerpolicy="no-referrer"
																onerror={() => {
																	if (asset.url) failedAssetUrls = { ...failedAssetUrls, [asset.url]: true };
																}}
																class="h-full w-full object-cover"
															/>
														{/if}
													</a>
												{/if}
												<div class="flex flex-col gap-1 p-3">
													<div class="flex items-center justify-between gap-2">
														<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-2">{asset.kind}</span>
														<span class="font-mono text-micro text-text-3">{asset.dims}</span>
													</div>
													<p class="truncate text-caption font-medium text-text">{asset.label}</p>
													{#if asset.note}<p class="text-label text-text-3">{asset.note}</p>{/if}
													{#if asset.url}
														<a href={asset.url} target="_blank" rel="noopener noreferrer" class="mt-1 inline-flex items-center gap-1 text-label text-accent hover:underline">
															<span>Open asset</span>
															<ExternalLink size={11} />
														</a>
													{/if}
												</div>
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if assetVideos.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Videos</p>
									<div class="grid gap-3 sm:grid-cols-2">
										{#each assetVideos as vid, idx (`vid-${idx}`)}
											<div class="flex items-center gap-3 rounded-md border border-border bg-bg p-3.5">
												<span class="flex size-10 shrink-0 items-center justify-center rounded-sm bg-surface-2 text-accent">
													<Film size={18} />
												</span>
												<div class="min-w-0 flex-1">
													<p class="truncate text-caption font-medium text-text">{vid.label}</p>
													<p class="font-mono text-micro text-text-3">{vid.dims}</p>
													{#if vid.url}
														<a href={vid.url} target="_blank" rel="noopener noreferrer" class="inline-flex items-center gap-1 text-label text-accent hover:underline">
															<span>Open video</span>
															<ExternalLink size={11} />
														</a>
													{/if}
												</div>
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if assetSvgIllustrations.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Inline SVG illustrations</p>
									<div class="grid gap-3 sm:grid-cols-2">
										{#each assetSvgIllustrations as ill, idx (`ill-${idx}`)}
											{@const uri = svgToDataUri(ill.svg)}
											<div class="flex flex-col gap-2 rounded-md border border-border bg-bg p-3.5">
												{#if uri}
													<div class="flex h-28 items-center justify-center rounded-sm border border-border bg-surface p-3">
														<img src={uri} alt={ill.name} class="max-h-full max-w-full object-contain" />
													</div>
												{/if}
												<span class="truncate text-caption font-medium text-text">{ill.name}</span>
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if assetImages.length === 0 && assetVideos.length === 0 && assetSvgIllustrations.length === 0}
								<p class="rounded-md border border-border bg-bg p-6 text-center text-caption text-text-3">No external assets cataloged for this reference.</p>
							{/if}
						</div>

					{:else if activeModule === 'logos'}
						<div class="flex flex-col gap-5">
							<div class="flex flex-wrap items-center justify-between gap-2">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Preview canvas</p>
								<div class="inline-flex rounded-sm border border-border-strong bg-bg p-0.5">
									<button
										type="button"
										onclick={() => (logoTileMode = 'slate')}
										class={[
											'h-7 rounded-xs px-2.5 text-label font-medium transition-colors',
											logoTileMode === 'slate' ? 'bg-surface-2 text-text' : 'text-text-3 hover:text-text',
										]}
									>
										Slate tile
									</button>
									<button
										type="button"
										onclick={() => (logoTileMode = 'dark')}
										class={[
											'h-7 rounded-xs px-2.5 text-label font-medium transition-colors',
											logoTileMode === 'dark' ? 'bg-surface-2 text-text' : 'text-text-3 hover:text-text',
										]}
									>
										Dark tile
									</button>
									<button
										type="button"
										onclick={() => (logoTileMode = 'light')}
										class={[
											'h-7 rounded-xs px-2.5 text-label font-medium transition-colors',
											logoTileMode === 'light' ? 'bg-surface-2 text-text' : 'text-text-3 hover:text-text',
										]}
									>
										Light tile
									</button>
								</div>
							</div>

							{#if primaryLogos.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Primary header & footer marks</p>
									<div class="grid gap-3 sm:grid-cols-2">
										{#each primaryLogos as logo, idx (`pl-${idx}`)}
											{@const uri = logo.svg ? svgToDataUri(logo.svg) : logo.url}
											<div class="flex flex-col gap-2 rounded-md border border-border bg-bg p-3.5">
												<span class="text-caption font-semibold text-text">{logo.label}</span>
												{#if uri}
													<div
														class="flex h-24 items-center justify-center rounded-sm border border-border p-4"
														style="background-color: {resolveLogoTileBg(logo.svg)};"
													>
														<img src={uri} alt={logo.label} referrerpolicy="no-referrer" class="max-h-full max-w-full object-contain" />
													</div>
												{/if}
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if favicons.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Favicons</p>
									<div class="flex flex-wrap gap-3">
										{#each favicons as fav, idx (`fav-${idx}`)}
											{@const uri = fav.svg ? svgToDataUri(fav.svg) : fav.url}
											{#if uri}
												<div class="flex items-center gap-2.5 rounded-md border border-border bg-bg px-3 py-2">
													<img src={uri} alt={fav.label} class="size-6 rounded-xs object-contain" />
													<span class="font-mono text-label text-text-2">{fav.label}</span>
												</div>
											{/if}
										{/each}
									</div>
								</div>
							{/if}

							{#if secondaryLogos.length > 0}
								<div class="flex flex-col gap-2.5">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Secondary & partner logos</p>
									<div class="grid grid-cols-2 gap-3 sm:grid-cols-3">
										{#each secondaryLogos as logo, idx (`sl-${idx}`)}
											{@const uri = logo.svg ? svgToDataUri(logo.svg) : logo.url}
											<div class="flex flex-col gap-2 rounded-md border border-border bg-bg p-3">
												{#if uri}
													<div
														class="flex h-16 items-center justify-center rounded-sm border border-border p-2.5"
														style="background-color: {resolveLogoTileBg(logo.svg)};"
													>
														<img src={uri} alt={logo.name} referrerpolicy="no-referrer" class="max-h-full max-w-full object-contain" />
													</div>
												{/if}
												<span class="truncate text-center font-mono text-micro text-text-3">{logo.name}</span>
											</div>
										{/each}
									</div>
								</div>
							{/if}

							{#if primaryLogos.length === 0 && favicons.length === 0 && secondaryLogos.length === 0}
								<p class="rounded-md border border-border bg-bg p-6 text-center text-caption text-text-3">No logo marks extracted for this reference yet.</p>
							{/if}
						</div>
					{/if}
				</div>
			</div>
		{/if}
	</dialog>
{/if}
