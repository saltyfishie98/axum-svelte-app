<script lang="ts">
	import { login, isAuthenticated } from '$lib/stores/auth';
	import { goto } from '$app/navigation';

	let username = $state('');
	let password = $state('');
	let error = $state('');
	let loading = $state(false);

	async function handleLogin() {
		error = '';
		loading = true;

		try {
			await login(username, password);
			goto('/');
		} catch (e: unknown) {
			if (e instanceof Error) {
				error = e.message;
			} else {
				error = 'Login failed';
			}
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if ($isAuthenticated) {
			goto('/');
		}
	});
</script>

<div class="login">
	<h1>My App</h1>

	<form
		onsubmit={(e) => {
			e.preventDefault();
			handleLogin();
		}}
	>
		<input type="text" placeholder="Username" bind:value={username} disabled={loading} />
		<input type="password" placeholder="Password" bind:value={password} disabled={loading} />
		<button type="submit" disabled={loading}>
			{loading ? 'Logging in...' : 'Login'}
		</button>

		{#if error}
			<p class="error">{error}</p>
		{/if}
	</form>
</div>

<style lang="scss">
	.login {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		min-height: 100vh;
		width: 100%;

		h1 {
			margin-bottom: 2rem;
		}

		form {
			display: flex;
			flex-direction: column;
			gap: 1rem;
			width: 300px;
		}

		input {
			padding: 0.75rem;
			border: 1px solid #ccc;
			border-radius: 4px;
			font-size: 1rem;
		}

		button {
			padding: 0.75rem;
			background: #2563eb;
			color: white;
			border: none;
			border-radius: 4px;
			font-size: 1rem;
			cursor: pointer;

			&:disabled {
				opacity: 0.6;
				cursor: not-allowed;
			}
		}

		.error {
			color: #dc2626;
			text-align: center;
		}
	}
</style>
