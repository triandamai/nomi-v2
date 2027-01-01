import type { Attachment } from 'svelte/attachments';

export const growing: Attachment<HTMLTextAreaElement> = (node) => {
	const fit = () => {
		node.style.height = 'auto';
		node.style.height = `${node.scrollHeight}px`;
	};
	fit();
	let width = node.clientWidth;
	const resized = new ResizeObserver(() => {
		if (node.clientWidth === width) return;
		width = node.clientWidth;
		fit();
	});
	resized.observe(node);
	node.addEventListener('input', fit);
	return () => {
		resized.disconnect();
		node.removeEventListener('input', fit);
	};
};
