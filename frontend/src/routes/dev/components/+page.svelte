<script lang="ts">
	import Accordion from '$lib/components/ui/accordion.svelte';
	import NavDrawer from '$lib/components/ui/nav_drawer.svelte';

	let openNav = $state(false);
</script>

<NavDrawer bind:opened={openNav}>
	{#snippet nav()}
		<a href="/login">exit</a>
	{/snippet}

	<h1>Component Library</h1>

	<section>
		<h2>Hamburger</h2>
		<section class="variants">
			<h3>Default</h3>
			<div>
				<button onclick={() => (openNav = true)}>☰</button>
			</div>
		</section>
	</section>

	<section>
		<h2>Accordion</h2>
		<section class="variants">
			<h3>Default</h3>
			<Accordion />
		</section>
		<section class="variants">
			<h3>Multiple</h3>
			<Accordion multiple />
		</section>
	</section>
</NavDrawer>

<style>
	h3 {
		color: #666;
	}

	section {
		margin-bottom: 2rem;
	}

	.variants {
		display: flex;
		gap: 1rem;
		align-items: center;
	}
</style>
