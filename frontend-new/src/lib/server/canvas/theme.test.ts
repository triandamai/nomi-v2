import { describe, expect, it } from 'vitest';
import { darkOf, hardToRead, readThemeSet, themeCss, withSet } from '$lib/canvas/theme';
import { changeTheme, findTheme } from './theme';

const LAYOUT = `@import 'tailwindcss';

:root {
	--radius: 0.5rem;
	--background: oklch(99% 0.004 90);
	--foreground: oklch(18% 0.015 260);
	--primary: oklch(52% 0.14 250); /* the brand: "blue"; */
	--primary-foreground: oklch(98% 0.005 250);
	--border: oklch(90% 0.008 260);
}

.dark {
	--background: oklch(15% 0.012 260);
	--foreground: oklch(96% 0.006 260);
	--primary: oklch(68% 0.14 250);
	--primary-foreground: oklch(15% 0.012 250);
	--border: oklch(28% 0.014 260);
}

@theme {
	--font-sans: ui-sans-serif, system-ui, sans-serif;
}

@theme inline {
	--color-background: var(--background);
	--color-primary: var(--primary);
	--radius-lg: var(--radius);
}
`;
const PLAIN = ':root { --bg: #ffffff; --text: #222222; --brand: #0f766e; }\nbody { color: var(--text); }\n';
const SHADCN = '@layer base {\n  :root {\n    --background: 0 0% 100%;\n    --primary: 222.2 47.4% 11.2%;\n  }\n  .dark {\n    --background: 222.2 84% 4.9%;\n    --primary: 210 40% 98%;\n  }\n}\n';

const theme = async (path: string, text: string) => (await findTheme([path, 'src/other.css'], async (one) => (one === path ? text : 'a { color: red }')))!;

describe('the theme of an app', () => {
	it('is read from its own stylesheet', async () => {
		const found = await theme('src/routes/layout.css', LAYOUT);
		expect(found.path).toBe('src/routes/layout.css');
		expect(found.colours.find((colour) => colour.name === 'primary')).toEqual({ name: 'primary', light: '#116bb5', dark: '#4c9deb' });
		expect(found.names).toMatchObject({ primary: 'primary', background: 'background', foreground: 'foreground', 'on-primary': 'primary-foreground', border: 'border' });
		expect(found.classes).toEqual(['background', 'primary']);
		expect(found.radius).toEqual({ name: 'radius', value: '0.5rem' });
		expect(found.fonts.body?.name).toBe('font-sans');
		expect(found.wrap).toEqual({ light: [':root'], dark: ['.dark'] });
	});

	it('is read when it has other names, or none', async () => {
		const found = await theme('styles.css', PLAIN);
		expect(found.names).toMatchObject({ primary: 'brand', background: 'bg', foreground: 'text' });
		expect(found.wrap.dark).toBeNull();
		expect(await findTheme(['a.css'], async () => 'a { color: red }')).toBeNull();
	});

	it('one colour changes every place that uses it', async () => {
		const found = await theme('src/routes/layout.css', LAYOUT);
		const next = changeTheme(LAYOUT, found, { colours: { primary: { light: '#0f766e', dark: '#2dd4bf' } } })!;
		const changed = next.split('\n').filter((line, index) => line !== LAYOUT.split('\n')[index]);
		expect(changed).toEqual(['\t--primary: oklch(51.1% 0.086 186.4); /* the brand: "blue"; */', '\t--primary: oklch(78.5% 0.133 181.9);']);
	});

	it('keeps the way the colours were written', async () => {
		const found = await theme('app/globals.css', SHADCN);
		expect(found.colours).toContainEqual({ name: 'primary', light: '#0f172a', dark: '#f8fafc' });
		const next = changeTheme(SHADCN, found, { colours: { primary: { light: '#0f766e', dark: null } } })!;
		expect(next).toBe(SHADCN.replace('222.2 47.4% 11.2%', '175.3 77.4% 26.1%'));
	});

	it('shows a colour the way the app reads it, before it is saved', async () => {
		const found = await theme('app/globals.css', SHADCN);
		expect(themeCss(found, { colours: { primary: { light: '#0f766e', dark: null } } })).toContain('--primary:175.3 77.4% 26.1% !important;');
	});

	it('dark follows', () => {
		const before = { name: 'primary', light: '#116bb5', dark: '#4c9deb' };
		const dark = darkOf('#0f766e', before)!;
		expect(dark).toMatch(/^#[0-9a-f]{6}$/);
		expect(dark > '#1').toBe(true);
		expect(darkOf('#ffffff', { name: 'background', light: '#fdfcf9', dark: '#090b0f' })).toMatch(/^#0|^#1/);
		expect(darkOf('#0f766e', { ...before, dark: null })).toBeNull();
	});

	it('text that is hard to read is pointed out', async () => {
		const found = await theme('src/routes/layout.css', LAYOUT);
		expect(hardToRead(found)).toEqual([]);
		const pale = withSet(found, { colours: { primary: { light: '#fde047', dark: '#fde047' } } });
		const [pair] = hardToRead(pale);
		expect(pair).toMatchObject({ text: 'primary-foreground', behind: 'primary', side: 'light' });
		expect(hardToRead(withSet(pale, { colours: { 'primary-foreground': { light: pair.better, dark: pale.colours.find((one) => one.name === 'primary-foreground')!.dark } } }))).toEqual([]);
	});

	it('changes the corners and the font, and loads the font', async () => {
		const found = await theme('src/routes/layout.css', LAYOUT);
		const next = changeTheme(LAYOUT, found, { radius: '1rem', body: 'Lora' })!;
		expect(next.startsWith("@import url('https://fonts.googleapis.com/css2?family=Lora:wght@400;500;600;700&display=swap');\n@import 'tailwindcss';")).toBe(true);
		expect(next).toContain('--radius: 1rem;');
		expect(next).toContain("--font-sans: 'Lora', ui-serif, Georgia, serif;");
		const again = changeTheme(next, (await theme('src/routes/layout.css', next))!, { body: 'Inter' })!;
		expect(again).not.toContain('Lora');
	});

	it('shows the change with the same rules the app has', async () => {
		const found = await theme('src/routes/layout.css', LAYOUT);
		expect(themeCss(found, { colours: { primary: { light: '#0f766e', dark: '#2dd4bf' } }, radius: '1rem' })).toBe(':root{--primary:#0f766e !important;--radius:1rem !important;}.dark{--primary:#2dd4bf !important;}');
	});

	it('takes only colours, corners and fonts it knows', () => {
		expect(readThemeSet({ colours: { primary: { light: '#0f766e', dark: null } }, radius: '1rem', body: 'Inter' })).toEqual({ colours: { primary: { light: '#0f766e', dark: null } }, radius: '1rem', body: 'Inter' });
		expect(readThemeSet({ colours: { primary: { light: 'red;} body{display:none', dark: null } } })).toBeNull();
		expect(readThemeSet({ radius: '9rem' })).toBeNull();
		expect(readThemeSet({ body: 'Comic Sans' })).toBeNull();
		expect(readThemeSet({})).toBeNull();
	});
});
