<script lang="ts">
	import { onMount } from 'svelte';
	import { apiFetch } from '$lib/api';

	interface Profile {
		username: string;
		role: string;
		created_at: string;
		last_login: string | null;
	}

	let profile = $state<Profile | null>(null);
	let currentPassword = $state('');
	let newPassword = $state('');
	let confirmPassword = $state('');
	let message = $state('');
	let error = $state('');

	onMount(async () => {
		const res = await apiFetch('/api/me');
		if (res.ok) profile = await res.json();
	});

	async function changePassword() {
		error = '';
		message = '';

		if (newPassword !== confirmPassword) {
			error = 'Passwords do not match';
			return;
		}

		try {
			const res = await apiFetch('/api/me/password', {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					current_password: currentPassword,
					new_password: newPassword
				})
			});

			if (!res.ok) {
				error = res.status === 401 ? 'Current password is incorrect' : 'Failed to change password';
				return;
			}

			message = 'Password changed';
			currentPassword = '';
			newPassword = '';
			confirmPassword = '';
		} catch (e: unknown) {
			if (e instanceof Error) {
				error = e.message;
			} else {
				error = 'failed to change user password';
			}
		}
	}
</script>

<h1>Profile</h1>

{#if profile}
	<div class="info">
		<p><strong>Username:</strong> {profile.username}</p>
		<p><strong>Role:</strong> {profile.role}</p>
		<p><strong>Member since:</strong> {new Date(profile.created_at).toLocaleDateString()}</p>
		<p>
			<strong>Last login:</strong>
			{profile.last_login ? new Date(profile.last_login).toLocaleString() : 'Never'}
		</p>
	</div>
{/if}

<h2>Change Password</h2>

<form
	onsubmit={(e) => {
		e.preventDefault();
		changePassword();
	}}
>
	<input type="password" placeholder="Current password" bind:value={currentPassword} required />
	<input type="password" placeholder="New password" bind:value={newPassword} required />
	<input type="password" placeholder="Confirm new password" bind:value={confirmPassword} required />
	<button type="submit">Change Password</button>

	{#if error}
		<p class="error">{error}</p>
	{/if}
	{#if message}
		<p class="success">{message}</p>
	{/if}
</form>

<style lang="scss">
	.info {
		margin-bottom: 2rem;

		p {
			margin: 0.25rem 0;
		}
	}

	form {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		max-width: 300px;

		input {
			padding: 0.5rem;
			border: 1px solid #ccc;
			border-radius: 4px;
		}

		button {
			padding: 0.5rem;
			background: #2563eb;
			color: white;
			border: none;
			border-radius: 4px;
			cursor: pointer;

			&:hover {
				background: #1d4ed8;
			}
		}
	}

	.error {
		color: #dc2626;
	}
	.success {
		color: #16a34a;
	}
</style>
