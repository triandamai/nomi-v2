import type { PreprocessorGroup } from 'svelte/compiler';

const FILE = /[/\\]@jis3r[/\\]icons[/\\]dist[/\\]icons[/\\]([\w-]+)\.svelte$/;

function swap(code: string, from: string | RegExp, to: (...found: string[]) => string, icon: string): string {
	if (code.search(from) < 0) throw new Error(`@jis3r/icons changed how "${icon}" is written; update vite-plugins/moving-icons.ts`);
	return code.replace(from, to);
}

function tagEnd(code: string, start: number): number {
	let depth = 0;
	for (let at = start; at < code.length; at++) {
		if (code[at] === '{') depth++;
		else if (code[at] === '}') depth--;
		else if (code[at] === '>' && depth === 0) return at;
	}
	return -1;
}

export function asPlainIcon(content: string, icon: string): string {
	let code = swap(content, /class: className = ''\s*\}: IconProps/, () => "class: className = '', ...rest }: IconProps & Record<string, unknown>", icon);
	code = swap(code, /<div\s+class=\{className\}\s+(?:aria-label="[^"]*"\s*|role="img"\s*|onmouse(?:enter|leave)=\{handleMouse(?:Enter|Leave)\}\s*)+>\s*<svg/, () => '<svg', icon);
	code = swap(code, /<\/svg>\s*<\/div>/, () => '</svg>', icon);
	const start = code.indexOf('<svg');
	const end = tagEnd(code, start);
	const tag = code.slice(start, end);
	const rests = content.includes('onmouseleave={handleMouseLeave}') ? ' oniconrest={handleMouseLeave}' : '';
	const own = tag.match(/\sclass="([^"]*)"/)?.[1];
	const named = `class={['lucide lucide-${icon}${own ? ` ${own}` : ''}', className]} oniconplay={handleMouseEnter}${rests} {...rest}`;
	return code.slice(0, start) + tag.replace(/\sclass="[^"]*"/, '').trimEnd() + ` ${named}` + code.slice(end);
}

export function movingIcons(): PreprocessorGroup {
	return {
		name: 'moving-icons',
		markup({ content, filename }) {
			const icon = filename?.match(FILE)?.[1];
			return icon ? { code: asPlainIcon(content, icon) } : undefined;
		},
	};
}
