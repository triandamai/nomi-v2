export type FileBeingWritten = { path: string; lines: number };

const KEY = (name: string) => `"${name}"`;
const LONGEST_PATH = 600;

function wholeString(json: string, name: string): { value: string; end: number } | null {
	const at = json.lastIndexOf(KEY(name));
	if (at < 0) return null;
	const found = /^\s*:\s*"((?:[^"\\]|\\.)*)"/.exec(json.slice(at + name.length + 2, at + LONGEST_PATH));
	if (!found) return null;
	try {
		return { value: JSON.parse(`"${found[1]}"`), end: at + name.length + 2 + found[0].length };
	} catch {
		return null;
	}
}

export function fileBeingWritten(json: string): FileBeingWritten | null {
	const path = wholeString(json, 'path');
	if (!path) return null;
	const key = json.indexOf(KEY('content'), path.end);
	const opening = key < 0 ? -1 : json.indexOf('"', key + KEY('content').length);
	if (opening < 0) return { path: path.value, lines: 0 };
	let lines = 1;
	for (let at = opening + 1; at < json.length; at += 1) {
		if (json[at] === '"') break;
		if (json[at] !== '\\') continue;
		at += 1;
		if (json[at] === 'n') lines += 1;
	}
	return { path: path.value, lines };
}
