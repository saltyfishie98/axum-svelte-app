<script lang="ts">
	import { user } from '$lib/stores/auth';
	import { apiFetch } from '$lib/api';
	import { onMount } from 'svelte';

	let health = $state('loading...');

	onMount(async () => {
		const res = await apiFetch('/api/health');
		health = JSON.stringify(await res.json(), null, 2);
	});
</script>

<h1>Dashboard</h1>
<p>Welcome, {$user?.username}</p>
<pre>{health}</pre>
