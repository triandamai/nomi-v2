import { describe, expect, it } from 'vitest';
import {
	BRAND_KIT_LIMITS,
	DEFAULT_BRAND_KIT_PALETTE,
	brandKitLogoHref,
	buildBrandKitPayload,
	fillFromSite,
	formStateFromBrandKit,
	humanBrandKitError,
	inkOn,
	normalizeHex,
	paletteHasAny,
	parseRadiusInput,
	validateBrandKitForm,
	validateHex,
	validateLogoFile,
	withScheme,
} from './brandKits';

describe('brandKits helpers', () => {
	it('normalizes and validates 6-digit hex colors', () => {
		expect(normalizeHex(' #2563eb ')).toBe('#2563EB');
		expect(normalizeHex('059669')).toBe('#059669');
		expect(validateHex('#a1b2c3')).toBe('#A1B2C3');
		expect(validateHex('112233')).toBe('#112233');
		expect(validateHex('#fff')).toBeNull();
		expect(validateHex('#zzzzzz')).toBeNull();
		expect(validateHex('')).toBeNull();
	});

	it('maps backend and status errors to plain human copy with no raw codes', () => {
		expect(humanBrandKitError(400, 'brand kit name is required')).toBe('Enter a name for this brand kit.');
		expect(humanBrandKitError(403, 'only owners and admins can manage')).toBe('Only workspace owners and admins can change brand kits.');
		expect(humanBrandKitError(404, 'brand kit not found')).toBe('This brand kit could not be found. Refresh the page and try again.');
		expect(humanBrandKitError(413, 'logo can be at most 2 MB')).toBe('Choose a logo image that is 2 MB or smaller.');
		expect(humanBrandKitError(422, 'could not fetch url')).toBe('We could not read colors from that website link. Try another link or enter colors manually.');
		expect(humanBrandKitError(500, 'sqlx error 500')).not.toMatch(/\b500\b|sqlx/i);
		expect(humanBrandKitError(503, 'ERR_CONNECTION_REFUSED')).not.toMatch(/\b503\b|ERR_/i);
	});

	it('validates logo file type and 2 MB size cap', () => {
		const validPng = new File([new Uint8Array(128)], 'logo.png', { type: 'image/png' });
		expect(validateLogoFile(validPng)).toBeNull();

		const svg = new File(['<svg/>'], 'logo.svg', { type: 'image/svg+xml' });
		expect(validateLogoFile(svg)).toBe('Choose a PNG, JPEG, WebP, or GIF image.');

		const empty = new File([], 'logo.png', { type: 'image/png' });
		expect(validateLogoFile(empty)).toBe('That image file looks empty. Choose another file.');

		const oversized = new File([new Uint8Array(BRAND_KIT_LIMITS.maxLogoBytes + 1)], 'big.webp', { type: 'image/webp' });
		expect(validateLogoFile(oversized)).toBe('Choose a logo image that is 2 MB or smaller.');
	});

	it('parses corner radius bounds (0 to 48 px)', () => {
		expect(parseRadiusInput('')).toEqual({ value: null, error: null });
		expect(parseRadiusInput('12')).toEqual({ value: 12, error: null });
		expect(parseRadiusInput('0')).toEqual({ value: 0, error: null });
		expect(parseRadiusInput('48')).toEqual({ value: 48, error: null });
		expect(parseRadiusInput('49').error).toBe('Corner radius must be a whole number between 0 and 48.');
		expect(parseRadiusInput('-2').error).toBe('Corner radius must be a whole number between 0 and 48.');
		expect(parseRadiusInput('12.5').error).toBe('Corner radius must be a whole number between 0 and 48.');
	});

	it('validates full form input and builds normalized API payload', () => {
		const badName = validateBrandKitForm({
			name: '   ',
			sourceUrl: '',
			palette: DEFAULT_BRAND_KIT_PALETTE,
			headingFont: 'Inter',
			bodyFont: 'Inter',
			monoFont: '',
			radiiInput: '12',
			toneNotes: '',
			dosAndDonts: '',
			isDefault: true,
		});
		expect(badName.name).toBe('Enter a name for this brand kit.');

		const badUrl = validateBrandKitForm({
			name: 'Warung Kopi',
			sourceUrl: 'ftp://example.com',
			palette: DEFAULT_BRAND_KIT_PALETTE,
			headingFont: '',
			bodyFont: '',
			monoFont: '',
			radiiInput: '',
			toneNotes: '',
			dosAndDonts: '',
			isDefault: false,
		});
		expect(badUrl.sourceUrl).toBe('Website link must start with https:// or http://.');

		const badHex = validateBrandKitForm({
			name: 'Warung Kopi',
			sourceUrl: '',
			palette: { ...DEFAULT_BRAND_KIT_PALETTE, accent: '#12' },
			headingFont: '',
			bodyFont: '',
			monoFont: '',
			radiiInput: '',
			toneNotes: '',
			dosAndDonts: '',
			isDefault: false,
		});
		expect(badHex.palette).toBe('Enter a valid 6-digit hex color like #2563EB.');

		const payload = buildBrandKitPayload(
			{
				name: '  Kopi Kita  ',
				sourceUrl: 'https://kopikita.id',
				palette: {
					bg: '#fafafa',
					surface: '#ffffff',
					ink: '#111827',
					muted: '#6b7280',
					accent: '059669',
					border: '#e5e7eb',
				},
				headingFont: ' Plus Jakarta Sans ',
				bodyFont: ' Inter ',
				monoFont: '',
				radiiInput: '12',
				toneNotes: 'Warm and direct',
				dosAndDonts: 'Use plain Bahasa Indonesia',
				isDefault: true,
			},
		);
		expect(payload).toEqual({
			name: 'Kopi Kita',
			is_default: true,
			source_url: 'https://kopikita.id',
			palette: {
				bg: '#FAFAFA',
				surface: '#FFFFFF',
				ink: '#111827',
				muted: '#6B7280',
				accent: '#059669',
				border: '#E5E7EB',
			},
			typography: {
				heading: 'Plus Jakarta Sans',
				body: 'Inter',
				mono: null,
			},
			radii_px: 12,
			tone_notes: 'Warm and direct',
			dos_and_donts: 'Use plain Bahasa Indonesia',
		});
	});

	it('rewrites backend brand kit logo paths to workspace proxy paths and detects empty palettes', () => {
		expect(brandKitLogoHref('org-1', '/api/orgs/org-1/brand-kits/kit-1/logo/abc.png')).toBe(
			'/settings/workspaces/org-1/brand-kits/kit-1/logo/abc.png',
		);
		expect(brandKitLogoHref('org-1', null)).toBeNull();
		expect(brandKitLogoHref('org-1', 'https://cdn.example/logo.png')).toBe('https://cdn.example/logo.png');

		expect(paletteHasAny({ bg: '', surface: '', ink: '', muted: '', accent: '', border: '' })).toBe(false);
		expect(paletteHasAny({ bg: '#FFFFFF', surface: '', ink: '', muted: '', accent: '', border: '' })).toBe(true);
	});

	it('fills the form from a website and keeps a name someone already typed', () => {
		const empty = formStateFromBrandKit(null);
		const site = {
			name: 'Kedai Senja',
			palette: { ...DEFAULT_BRAND_KIT_PALETTE, accent: '#c2410c', bg: 'oops' },
			typography: { heading: 'Fraunces', body: 'Inter' },
		};
		const filled = fillFromSite(empty, site);
		expect(filled).toMatchObject({ name: 'Kedai Senja', headingFont: 'Fraunces', bodyFont: 'Inter' });
		expect(filled.palette).toMatchObject({ accent: '#C2410C', bg: '#FFFFFF' });
		expect(fillFromSite({ ...empty, name: 'Kopi Kita' }, site).name).toBe('Kopi Kita');
		expect(fillFromSite({ ...empty, headingFont: 'Lora' }, { name: null, palette: null, typography: null })).toEqual({ ...empty, headingFont: 'Lora' });
	});

	it('picks readable text for a color and completes a bare web address', () => {
		expect([inkOn('#FFFFFF'), inkOn('#111827'), inkOn('#059669'), inkOn('#FACC15')]).toEqual(['#000000', '#FFFFFF', '#FFFFFF', '#000000']);
		expect([withScheme('kedaisenja.id'), withScheme('http://a.id'), withScheme('ftp://a.id'), withScheme(' ')]).toEqual(['https://kedaisenja.id', 'http://a.id', 'ftp://a.id', '']);
	});
});
