<script>
	import { onMount } from 'svelte';

	let data = $state('loading...');

	onMount(async () => {
		const res = await fetch('/api/tags');
		data = JSON.stringify(await res.json(), null, 2);
	});
</script>

<h1>Tags</h1>
<a href="/">Home</a>
<pre>{data}</pre>
