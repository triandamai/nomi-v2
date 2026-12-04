<!-- While Sora is still making the next image, it sits where it will land with its step and time. -->
<script lang="ts">
	import ChatImages from '$lib/ds/thread/ChatImages.svelte';

	const tile = (fill: string) => `data:image/svg+xml;utf8,<svg xmlns="http://www.w3.org/2000/svg" width="712" height="400"><rect width="712" height="400" fill="${fill}"/></svg>`;
	const images = ['%235a3b26', '%233f2a1c'].map((fill, index) => ({ src: tile(fill), alt: `Image ${index + 1} of 3`, downloadHref: '#' }));
</script>

<ChatImages {images} meta="2 of 3 images · $0.08" making={{ label: 'Making image 3', elapsed: '00:09' }} onopen={() => {}} />
