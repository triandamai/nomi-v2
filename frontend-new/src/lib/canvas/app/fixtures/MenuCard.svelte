<script lang="ts">
	let { name, price }: { name: string; price: string } = $props();
</script>

<article>
	<h3>{name}</h3>
	<p>{price}</p>
	<small>Stok hari ini</small>
</article>
