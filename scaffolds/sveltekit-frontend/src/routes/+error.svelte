<script lang="ts">
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.ts';
</script>

<main class="flex min-h-screen flex-col items-center justify-center gap-3 p-8 text-center">
	<h1 class="text-xl font-semibold">
		{page.status === 404 ? 'Page not found' : 'Something went wrong'}
	</h1>
	<p class="max-w-md text-sm text-muted-foreground">
		{page.status === 404
			? 'The page you are looking for does not exist or may have moved.'
			: 'Please refresh the page or head back home.'}
	</p>
	<Button href="/" class="mt-2">Back to home</Button>
</main>
