<script lang="ts">
	import Button from './components/ui/Button.svelte';
	import MenuCard from './MenuCard.svelte';

	let menu = [
		{ name: 'Latte', price: 'Rp 28.000' },
		{ name: 'Americano', price: 'Rp 24.000' },
	];
</script>

<main>
	<h1 class="font-medium">Kopi Teduh</h1>
	<Button class="w-full">Bayar</Button>
	<a href="/menu"><svg viewBox="0 0 10 10" width="10" height="10"><path d="M0 0h10v10z" /></svg> Lihat menu</a>
	<ul>
		{#each menu as item (item.name)}
			<li>
				<MenuCard name={item.name} price={item.price} />
			</li>
		{/each}
	</ul>
</main>
