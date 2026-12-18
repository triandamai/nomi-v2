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

export const PALETTE_FIELDS: readonly { key: keyof BrandKitPaletteSet; label: string }[] = [
	{ key: 'bg', label: 'Background' },
	{ key: 'surface', label: 'Surface' },
	{ key: 'ink', label: 'Text' },
	{ key: 'muted', label: 'Muted text' },
	{ key: 'accent', label: 'Accent' },
	{ key: 'border', label: 'Border' },
];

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
		return { value: null, error: 'Corner radius must be a whole number between 0 and 48.' };
	}
	const parsed = Number.parseInt(trimmed, 10);
	if (parsed < 0 || parsed > BRAND_KIT_LIMITS.maxRadiiPx) {
		return { value: null, error: 'Corner radius must be a whole number between 0 and 48.' };
	}
	return { value: parsed, error: null };
}

export function validateLogoFile(file: File | null | undefined): string | null {
	if (!file) return 'Choose an image file to upload.';
	if (!ALLOWED_LOGO_TYPES.includes(file.type as (typeof ALLOWED_LOGO_TYPES)[number])) {
		return 'Choose a PNG, JPEG, WebP, or GIF image.';
	}
	if (file.size === 0) return 'That image file looks empty. Choose another file.';
	if (file.size > BRAND_KIT_LIMITS.maxLogoBytes) {
		return 'Choose a logo image that is 2 MB or smaller.';
	}
	return null;
}

export function humanBrandKitError(status: number, rawMessage?: string): string {
	const lower = (rawMessage ?? '').toLowerCase();
	if (status === 401) return 'Your session ended. Sign in again to save changes.';
	if (status === 403) return 'Only workspace owners and admins can change brand kits.';
	if (status === 404) return 'This brand kit could not be found. Refresh the page and try again.';
	if (status === 413 || lower.includes('at most 2 mb')) return 'Choose a logo image that is 2 MB or smaller.';
	if (status === 422 || lower.includes('reference') || lower.includes('fetch')) {
		return 'We could not read colors from that website link. Try another link or enter colors manually.';
	}
	if (lower.includes('name is required') || lower.includes('name must be')) {
		return 'Enter a name for this brand kit.';
	}
	if (lower.includes('hex color')) return 'Enter a valid 6-digit hex color like #2563EB.';
	if (lower.includes('radii_px')) return 'Corner radius must be a whole number between 0 and 48.';
	if (lower.includes('https://') || lower.includes('http://')) {
		return 'Website link must start with https:// or http://.';
	}
	if (lower.includes('png, jpeg, webp or gif') || lower.includes('image format')) {
		return 'Choose a PNG, JPEG, WebP, or GIF image.';
	}
	if (lower.includes('logo image is empty')) return 'That image file looks empty. Choose another file.';
	if (status >= 500 || status === 0) return 'We could not reach the server right now. Try again in a moment.';
	return 'Could not save this brand kit. Check your details and try again.';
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

export function validateBrandKitForm(state: BrandKitFormState, extractFromUrl = false): BrandKitFormErrors {
	const errors: BrandKitFormErrors = {};
	const nameLen = [...state.name.trim()].length;
	if (nameLen === 0 || nameLen > BRAND_KIT_LIMITS.maxNameChars) {
		errors.name = 'Enter a name for this brand kit.';
	}
	const url = state.sourceUrl.trim();
	if (url) {
		if ([...url].length > BRAND_KIT_LIMITS.maxSourceUrlChars) {
			errors.sourceUrl = 'Website link is too long.';
		} else if (!(url.startsWith('https://') || url.startsWith('http://'))) {
			errors.sourceUrl = 'Website link must start with https:// or http://.';
		}
	} else if (extractFromUrl) {
		errors.sourceUrl = 'Paste a website link starting with https:// or http://.';
	}
	if (!extractFromUrl) {
		const invalid = PALETTE_FIELDS.some(({ key }) => !validateHex(state.palette[key]));
		if (invalid) errors.palette = 'Enter a valid 6-digit hex color like #2563EB.';
	}
	const fontTooLong = [state.headingFont, state.bodyFont, state.monoFont].some(
		(value) => [...value.trim()].length > BRAND_KIT_LIMITS.maxFontChars,
	);
	if (fontTooLong) errors.typography = 'Font names must be 120 characters or fewer.';
	const radius = parseRadiusInput(state.radiiInput);
	if (radius.error) errors.radiiInput = radius.error;
	if ([...state.toneNotes].length > BRAND_KIT_LIMITS.maxToneChars) {
		errors.toneNotes = 'Tone notes must be 1,000 characters or fewer.';
	}
	if ([...state.dosAndDonts].length > BRAND_KIT_LIMITS.maxDosAndDontsChars) {
		errors.dosAndDonts = 'Brand rules must be 1,000 characters or fewer.';
	}
	return errors;
}

export function buildBrandKitPayload(state: BrandKitFormState, extractFromUrl: boolean): BrandKitInput {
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
	if (!extractFromUrl) {
		payload.palette = {
			bg: normalizeHex(state.palette.bg),
			surface: normalizeHex(state.palette.surface),
			ink: normalizeHex(state.palette.ink),
			muted: normalizeHex(state.palette.muted),
			accent: normalizeHex(state.palette.accent),
			border: normalizeHex(state.palette.border),
		};
	}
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
