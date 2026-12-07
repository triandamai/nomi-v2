import { error } from '@sveltejs/kit';
import { me } from '$lib/server/api';
import { getOnlineMemberIds, subscribeChatEvents, type ChatStreamEvent } from '$lib/server/chat-events';
import { getAccessibleChannelIds } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, request }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });

	let accessible = await getAccessibleChannelIds(memberId);
	const encoder = new TextEncoder();

	let cleanup = () => {};
	const stream = new ReadableStream<Uint8Array>({
		start(controller) {
			let closed = false;
			const write = (event: string, data: unknown) => {
				if (closed) return;
				try {
					controller.enqueue(encoder.encode(`event: ${event}\ndata: ${JSON.stringify(data)}\n\n`));
				} catch {
					closed = true;
				}
			};

			write('ready', { onlineMemberIds: getOnlineMemberIds() });

			const unsub = subscribeChatEvents(memberId, (ev: ChatStreamEvent) => {
				if (closed) return;
				if (ev.type === 'presence') {
					write('chat', ev);
					return;
				}
				if (ev.type === 'channel:update') {
					void getAccessibleChannelIds(memberId)
						.then((next) => {
							accessible = next;
							if (accessible.has(ev.channelId)) write('chat', ev);
						})
						.catch(() => {});
					return;
				}
				if (accessible.has(ev.channelId)) {
					write('chat', ev);
				}
			});

			const heartbeat = setInterval(() => {
				if (closed) return;
				try {
					controller.enqueue(encoder.encode(': ping\n\n'));
				} catch {
					closed = true;
				}
			}, 25_000);

			cleanup = () => {
				if (closed) return;
				closed = true;
				clearInterval(heartbeat);
				unsub();
				try {
					controller.close();
				} catch {}
			};

			request.signal.addEventListener('abort', cleanup, { once: true });
		},
		cancel() {
			cleanup();
		},
	});

	return new Response(stream, {
		headers: {
			'content-type': 'text/event-stream; charset=utf-8',
			'cache-control': 'no-cache, no-transform',
			connection: 'keep-alive',
			'x-accel-buffering': 'no',
		},
	});
};
