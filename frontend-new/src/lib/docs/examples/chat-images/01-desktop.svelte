<!-- A reply's images on a desktop: two to a row, Open and Download on hover, the line under them. -->
<script lang="ts">
	import ChatImages from '$lib/ds/thread/ChatImages.svelte';

	const tile = (fill: string) => `data:image/svg+xml;utf8,<svg xmlns="http://www.w3.org/2000/svg" width="712" height="400"><rect width="712" height="400" fill="${fill}"/></svg>`;
	const images = ['%235a3b26', '%233f2a1c', '%236e4a30'].map((fill, index) => ({ src: tile(fill), alt: `Image ${index + 1} of 3`, downloadHref: '#' }));
</script>

<ChatImages {images} meta="3 images · $0.12" onopen={() => {}} />
