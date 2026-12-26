import { m } from '$lib/paraglide/messages';

export type BrandKitPaletteSet = {
	bg: string;
	surface: string;
	ink: string;
	muted: string;
	accent: string;
	border: string;
};

export type BrandKitPalette = BrandKitPaletteSet & {
	dark?: BrandKitPaletteSet | null;
};

export type BrandKitTypography = {
	heading: string;
	body: string;
	mono?: string | null;
};

export type BrandKit = {
	id: string;
	org_id: string;
	name: string;
	is_default: boolean;
	logo_url: string | null;
	palette: BrandKitPalette;
	typography: BrandKitTypography;
	radii_px: number | null;
	tone_notes: string;
	dos_and_donts: string;
	source_url: string | null;
	created_by: string | null;
	created_at: string;
	updated_at: string;
};

export type BrandKitInput = {
	name?: string;
	is_default?: boolean;
	logo_url?: string | null;
	palette?: BrandKitPalette;
	typography?: BrandKitTypography;
	radii_px?: number | null;
	tone_notes?: string;
	dos_and_donts?: string;
	source_url?: string | null;
};

export type BrandKitFormState = {
	name: string;
	sourceUrl: string;
	palette: BrandKitPaletteSet;
	headingFont: string;
	bodyFont: string;
	monoFont: string;
	radiiInput: string;
	toneNotes: string;
	dosAndDonts: string;
	isDefault: boolean;
};

export type BrandKitFormErrors = Partial<
	Record<'name' | 'sourceUrl' | 'palette' | 'typography' | 'radiiInput' | 'toneNotes' | 'dosAndDonts', string>
>;

export const BRAND_KIT_LIMITS = {
	maxNameChars: 120,
	maxRadiiPx: 48,
	maxToneChars: 1000,
	maxDosAndDontsChars: 1000,
	maxSourceUrlChars: 2048,
	maxFontChars: 120,
	maxLogoBytes: 2 * 1024 * 1024,
} as const;

export const ALLOWED_LOGO_TYPES = ['image/png', 'image/jpeg', 'image/webp', 'image/gif'] as const;

export type SiteBrand = { name: string | null; palette: BrandKitPalette | null; typography: BrandKitTypography | null };

export type PaletteField = { key: keyof BrandKitPaletteSet; label: () => string };

export const PALETTE_FIELDS: readonly PaletteField[] = [
	{ key: 'bg', label: m.brand_kit_color_bg },
	{ key: 'surface', label: m.brand_kit_color_surface },
	{ key: 'ink', label: m.brand_kit_color_ink },
	{ key: 'muted', label: m.brand_kit_color_muted },
	{ key: 'accent', label: m.brand_kit_color_accent },
	{ key: 'border', label: m.brand_kit_color_border },
];

const MAIN_COLORS: readonly (keyof BrandKitPaletteSet)[] = ['accent', 'bg', 'ink'];
export const MAIN_PALETTE_FIELDS = MAIN_COLORS.map((key) => PALETTE_FIELDS.find((field) => field.key === key)!);
export const MORE_PALETTE_FIELDS = PALETTE_FIELDS.filter((field) => !MAIN_COLORS.includes(field.key));

export const DEFAULT_BRAND_KIT_PALETTE: BrandKitPaletteSet = {
	bg: '#FFFFFF',
	surface: '#F4F4F5',
	ink: '#111827',
	muted: '#52525B',
	accent: '#059669',
	border: '#E4E4E7',
};

const HEX_PATTERN = /^#[0-9A-Fa-f]{6}$/;
const INTEGER_PATTERN = /^\d+$/;
const LOGO_PATH_PATTERN = /^\/api\/orgs\/([^/]+)\/brand-kits\/([^/]+)\/logo\/([^/]+)$/;

export function normalizeHex(raw: string): string {
	const trimmed = raw.trim();
	if (!trimmed) return '';
	const prefixed = trimmed.startsWith('#') ? trimmed : `#${trimmed}`;
	return prefixed.toUpperCase();
}

export function validateHex(raw: string): string | null {
	const normalized = normalizeHex(raw);
	return HEX_PATTERN.test(normalized) ? normalized : null;
}

export function inkOn(hex: string): '#000000' | '#FFFFFF' {
	const value = validateHex(hex);
	if (!value) return '#000000';
	const [red, green, blue] = [1, 3, 5].map((at) => {
		const channel = Number.parseInt(value.slice(at, at + 2), 16) / 255;
		return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
	});
	return 0.2126 * red + 0.7152 * green + 0.0722 * blue > 0.3 ? '#000000' : '#FFFFFF';
}

export function withScheme(raw: string): string {
	const url = raw.trim();
	return !url || /^[a-z][a-z\d+.-]*:/i.test(url) ? url : `https://${url}`;
}

export function fillFromSite(state: BrandKitFormState, site: SiteBrand): BrandKitFormState {
	const palette = { ...state.palette };
	for (const { key } of PALETTE_FIELDS) palette[key] = validateHex(site.palette?.[key] ?? '') ?? palette[key];
	return {
		...state,
		palette,
		name: state.name.trim() ? state.name : (site.name ?? ''),
		headingFont: site.typography?.heading || state.headingFont,
		bodyFont: site.typography?.body || state.bodyFont,
	};
}

export function paletteHasAny(palette: Partial<BrandKitPaletteSet> | null | undefined): boolean {
	if (!palette) return false;
	return PALETTE_FIELDS.some(({ key }) => Boolean(palette[key]?.trim()));
}

export function paletteSwatches(palette: Partial<BrandKitPaletteSet> | null | undefined): string[] {
	if (!palette) return [];
	return PALETTE_FIELDS.map(({ key }) => validateHex(palette[key] ?? '')).filter((hex): hex is string => hex !== null);
}

export function parseRadiusInput(raw: string): { value: number | null; error: string | null } {
	const trimmed = raw.trim();
	if (!trimmed) return { value: null, error: null };
	if (!INTEGER_PATTERN.test(trimmed)) {
		return { value: null, error: m.brand_kit_err_radius() };
	}
	const parsed = Number.parseInt(trimmed, 10);
	if (parsed < 0 || parsed > BRAND_KIT_LIMITS.maxRadiiPx) {
		return { value: null, error: m.brand_kit_err_radius() };
	}
	return { value: parsed, error: null };
}

export function validateLogoFile(file: File | null | undefined): string | null {
	if (!file) return m.brand_kit_err_file();
	if (!ALLOWED_LOGO_TYPES.includes(file.type as (typeof ALLOWED_LOGO_TYPES)[number])) {
		return m.brand_kit_err_type();
	}
	if (file.size === 0) return m.brand_kit_err_empty();
	if (file.size > BRAND_KIT_LIMITS.maxLogoBytes) {
		return m.brand_kit_err_size();
	}
	return null;
}

export function humanBrandKitError(status: number, rawMessage?: string): string {
	const lower = (rawMessage ?? '').toLowerCase();
	if (status === 401) return m.brand_kit_err_session();
	if (status === 403) return m.brand_kit_err_role();
	if (status === 404) return m.brand_kit_err_missing();
	if (status === 413 || lower.includes('at most 2 mb')) return m.brand_kit_err_size();
	if (status === 422 || lower.includes('reference') || lower.includes('fetch')) {
		return m.brand_kit_err_site();
	}
	if (lower.includes('name is required') || lower.includes('name must be')) {
		return m.brand_kit_err_name();
	}
	if (lower.includes('hex color')) return m.brand_kit_err_hex();
	if (lower.includes('radii_px')) return m.brand_kit_err_radius();
	if (lower.includes('https://') || lower.includes('http://')) {
		return m.brand_kit_err_link();
	}
	if (lower.includes('png, jpeg, webp or gif') || lower.includes('image format')) {
		return m.brand_kit_err_type();
	}
	if (lower.includes('logo image is empty')) return m.brand_kit_err_empty();
	if (status >= 500 || status === 0) return m.brand_kit_err_server();
	return m.brand_kit_err_save();
}

export function formStateFromBrandKit(kit: BrandKit | null): BrandKitFormState {
	if (!kit) {
		return {
			name: '',
			sourceUrl: '',
			palette: { ...DEFAULT_BRAND_KIT_PALETTE },
			headingFont: '',
			bodyFont: '',
			monoFont: '',
			radiiInput: '12',
			toneNotes: '',
			dosAndDonts: '',
			isDefault: false,
		};
	}
	return {
		name: kit.name,
		sourceUrl: kit.source_url ?? '',
		palette: {
			bg: kit.palette?.bg || DEFAULT_BRAND_KIT_PALETTE.bg,
			surface: kit.palette?.surface || DEFAULT_BRAND_KIT_PALETTE.surface,
			ink: kit.palette?.ink || DEFAULT_BRAND_KIT_PALETTE.ink,
			muted: kit.palette?.muted || DEFAULT_BRAND_KIT_PALETTE.muted,
			accent: kit.palette?.accent || DEFAULT_BRAND_KIT_PALETTE.accent,
			border: kit.palette?.border || DEFAULT_BRAND_KIT_PALETTE.border,
		},
		headingFont: kit.typography?.heading ?? '',
		bodyFont: kit.typography?.body ?? '',
		monoFont: kit.typography?.mono ?? '',
		radiiInput: kit.radii_px === null || kit.radii_px === undefined ? '' : String(kit.radii_px),
		toneNotes: kit.tone_notes ?? '',
		dosAndDonts: kit.dos_and_donts ?? '',
		isDefault: Boolean(kit.is_default),
	};
}

export function validateBrandKitForm(state: BrandKitFormState): BrandKitFormErrors {
	const errors: BrandKitFormErrors = {};
	const nameLen = [...state.name.trim()].length;
	if (nameLen === 0 || nameLen > BRAND_KIT_LIMITS.maxNameChars) {
		errors.name = m.brand_kit_err_name();
	}
	const url = state.sourceUrl.trim();
	if (url) {
		if ([...url].length > BRAND_KIT_LIMITS.maxSourceUrlChars) {
			errors.sourceUrl = m.brand_kit_err_link_long();
		} else if (!(url.startsWith('https://') || url.startsWith('http://'))) {
			errors.sourceUrl = m.brand_kit_err_link();
		}
	}
	if (PALETTE_FIELDS.some(({ key }) => !validateHex(state.palette[key]))) errors.palette = m.brand_kit_err_hex();
	const fontTooLong = [state.headingFont, state.bodyFont, state.monoFont].some(
		(value) => [...value.trim()].length > BRAND_KIT_LIMITS.maxFontChars,
	);
	if (fontTooLong) errors.typography = m.brand_kit_err_fonts();
	const radius = parseRadiusInput(state.radiiInput);
	if (radius.error) errors.radiiInput = radius.error;
	if ([...state.toneNotes].length > BRAND_KIT_LIMITS.maxToneChars) {
		errors.toneNotes = m.brand_kit_err_tone();
	}
	if ([...state.dosAndDonts].length > BRAND_KIT_LIMITS.maxDosAndDontsChars) {
		errors.dosAndDonts = m.brand_kit_err_rules();
	}
	return errors;
}

export function buildBrandKitPayload(state: BrandKitFormState): BrandKitInput {
	const sourceUrl = state.sourceUrl.trim();
	const radius = parseRadiusInput(state.radiiInput).value;
	const heading = state.headingFont.trim();
	const body = state.bodyFont.trim();
	const mono = state.monoFont.trim();
	const payload: BrandKitInput = {
		name: state.name.trim(),
		is_default: state.isDefault,
		radii_px: radius,
		tone_notes: state.toneNotes.trim(),
		dos_and_donts: state.dosAndDonts.trim(),
	};
	if (sourceUrl) payload.source_url = sourceUrl;
	payload.palette = Object.fromEntries(PALETTE_FIELDS.map(({ key }) => [key, normalizeHex(state.palette[key])])) as BrandKitPaletteSet;
	if (heading || body || mono) {
		payload.typography = { heading, body, mono: mono || null };
	}
	return payload;
}

export function brandKitLogoHref(orgId: string, logoUrl: string | null | undefined): string | null {
	if (!logoUrl) return null;
	const match = LOGO_PATH_PATTERN.exec(logoUrl);
	if (match) {
		const [, , kitId, file] = match;
		return `/settings/workspaces/${encodeURIComponent(orgId)}/brand-kits/${encodeURIComponent(kitId)}/logo/${encodeURIComponent(file)}`;
	}
	return logoUrl;
}
