import type { HighlighterCore, LanguageInput } from 'shiki/core';

export const SHIKI_THEMES = { light: 'github-light', dark: 'github-dark' } as const;
export const SHIKI_TOKENIZE_TIME_LIMIT = 5_000;

const LANG_LOADERS = {
	javascript: () => import('shiki/langs/javascript.mjs'),
	typescript: () => import('shiki/langs/typescript.mjs'),
	jsx: () => import('shiki/langs/jsx.mjs'),
	tsx: () => import('shiki/langs/tsx.mjs'),
	svelte: () => import('shiki/langs/svelte.mjs'),
	vue: () => import('shiki/langs/vue.mjs'),
	json: () => import('shiki/langs/json.mjs'),
	jsonc: () => import('shiki/langs/jsonc.mjs'),
	python: () => import('shiki/langs/python.mjs'),
	rust: () => import('shiki/langs/rust.mjs'),
	go: () => import('shiki/langs/go.mjs'),
	java: () => import('shiki/langs/java.mjs'),
	kotlin: () => import('shiki/langs/kotlin.mjs'),
	bash: () => import('shiki/langs/bash.mjs'),
	shell: () => import('shiki/langs/shellscript.mjs'),
	sql: () => import('shiki/langs/sql.mjs'),
	html: () => import('shiki/langs/html.mjs'),
	css: () => import('shiki/langs/css.mjs'),
	scss: () => import('shiki/langs/scss.mjs'),
	yaml: () => import('shiki/langs/yaml.mjs'),
	toml: () => import('shiki/langs/toml.mjs'),
	markdown: () => import('shiki/langs/markdown.mjs'),
	diff: () => import('shiki/langs/diff.mjs'),
	dockerfile: () => import('shiki/langs/dockerfile.mjs'),
	prisma: () => import('shiki/langs/prisma.mjs'),
} as const satisfies Record<string, () => Promise<LanguageInput>>;

export type SupportedLanguage = keyof typeof LANG_LOADERS;

const ALIASES: Record<string, SupportedLanguage> = {
	js: 'javascript',
	mjs: 'javascript',
	cjs: 'javascript',
	ts: 'typescript',
	mts: 'typescript',
	cts: 'typescript',
	py: 'python',
	rs: 'rust',
	kt: 'kotlin',
	sh: 'bash',
	shellscript: 'shell',
	zsh: 'bash',
	yml: 'yaml',
	md: 'markdown',
	docker: 'dockerfile',
};

let corePromise: Promise<HighlighterCore> | undefined;
const loadingLangs = new Map<SupportedLanguage, Promise<void>>();

export function resolveLanguage(raw: string | undefined | null): SupportedLanguage | null {
	if (!raw) return null;
	const key = raw.trim().toLowerCase();
	if (Object.hasOwn(LANG_LOADERS, key)) return key as SupportedLanguage;
	return ALIASES[key] ?? null;
}

async function startHighlighter(): Promise<HighlighterCore> {
	const [{ createHighlighterCore }, { createJavaScriptRegexEngine }, light, dark] = await Promise.all([
		import('shiki/core'),
		import('shiki/engine/javascript'),
		import('shiki/themes/github-light.mjs'),
		import('shiki/themes/github-dark.mjs'),
	]);
	return createHighlighterCore({ themes: [light.default, dark.default], langs: [], engine: createJavaScriptRegexEngine({ forgiving: true }) });
}

export function getShikiCore(): Promise<HighlighterCore> {
	if (!corePromise) {
		corePromise = startHighlighter().catch((err) => {
			corePromise = undefined;
			throw err;
		});
	}
	return corePromise;
}

export async function loadShikiLanguage(raw: string | undefined | null): Promise<{ highlighter: HighlighterCore; lang: SupportedLanguage } | null> {
	const lang = resolveLanguage(raw);
	if (!lang) return null;
	const highlighter = await getShikiCore();
	if (!highlighter.getLoadedLanguages().includes(lang)) {
		let pending = loadingLangs.get(lang);
		if (!pending) {
			pending = LANG_LOADERS[lang]()
				.then((mod) => highlighter.loadLanguage(mod))
				.finally(() => loadingLangs.delete(lang));
			loadingLangs.set(lang, pending);
		}
		await pending;
	}
	return { highlighter, lang };
}
