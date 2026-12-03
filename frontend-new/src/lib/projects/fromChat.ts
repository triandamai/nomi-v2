// A project opened by itself from the chat that started it (`?from=<chat id>`): the toast's way
// back to that chat, and the project's address without the mark, so a reload doesn't say it again.
export function fromChat(url: URL): { chat: string; href: string; rest: string } | null {
	const chat = url.searchParams.get('from');
	if (!chat || !/^[\w-]+$/.test(chat)) return null;
	const rest = new URL(url);
	rest.searchParams.delete('from');
	return { chat, href: `/chat/${chat}`, rest: rest.pathname + rest.search };
}
