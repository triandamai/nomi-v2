import { describe, expect, it } from 'vitest';
import { isLegalSlug, legalHref, legalLang, legalPdf, legalVersionHref } from './links';

describe('the legal documents’ addresses', () => {
	it('reads the language from the address: English only when asked for, else the binding Indonesian', () => {
		expect(legalLang('en')).toBe('en');
		expect(legalLang('id')).toBe('id');
		expect(legalLang(null)).toBe('id');
		expect(legalLang('fr')).toBe('id');
	});

	it('names a document’s page, an older version’s, and their PDFs', () => {
		expect(legalHref('privasi', 'id')).toBe('/legal/privasi');
		expect(legalHref('privasi', 'en')).toBe('/legal/privasi?lang=en');
		expect(legalVersionHref('privasi', '1.0', 'en')).toBe('/legal/privasi/v/1.0?lang=en');
		expect(legalPdf('privasi', 'id')).toBe('/legal/privasi/pdf');
		expect(legalPdf('privasi', 'en', '0.9')).toBe('/legal/privasi/v/0.9/pdf?lang=en');
	});

	it('takes any slug an admin can give a document, and nothing that could leave the path', () => {
		expect(isLegalSlug('privasi')).toBe(true);
		expect(isLegalSlug('data-retention-2')).toBe(true);
		expect(isLegalSlug('../admin')).toBe(false);
		expect(isLegalSlug('')).toBe(false);
	});
});
