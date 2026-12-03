<!-- The same images on a phone: the first wide, the rest in pairs; a tap opens one large. -->
<script lang="ts">
	import ChatImages from '$lib/ds/thread/ChatImages.svelte';

	const tile = (fill: string) => `data:image/svg+xml;utf8,<svg xmlns="http://www.w3.org/2000/svg" width="716" height="400"><rect width="716" height="400" fill="${fill}"/></svg>`;
	const images = ['%235a3b26', '%233f2a1c', '%236e4a30'].map((fill, index) => ({ src: tile(fill), alt: `Image ${index + 1} of 3`, downloadHref: '#' }));
</script>

<div class="w-89.5">
	<ChatImages {images} meta="3 images · $0.12" phone onopen={() => {}} />
</div>
