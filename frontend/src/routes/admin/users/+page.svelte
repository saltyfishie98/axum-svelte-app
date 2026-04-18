<script lang="ts">
	import { onMount } from 'svelte';
	import { apiFetch } from '$lib/api';
	import { user as currentUser } from '$lib/stores/auth';
	import { goto } from '$app/navigation';
	import { Button, Select, Switch, Collapsible, Separator } from 'bits-ui';

	interface User {
		id: string;
		username: string;
		role: string;
		is_active: boolean;
		created_at: string;
		last_login: string | null;
	}

	const roles = ['viewer', 'operator', 'engineer', 'admin'];

	let users = $state<User[]>([]);
	let error = $state('');
	let showCreate = $state(false);
	let newUsername = $state('');
	let newPassword = $state('');
	let newRole = $state('viewer');

	let editingId = $state<string | null>(null);
	let editRole = $state('');
	let editActive = $state(false);

	let resetId = $state<string | null>(null);
	let resetPassword = $state('');

	$effect(() => {
		if ($currentUser && $currentUser.role !== 'admin' && $currentUser.role !== 'superadmin') {
			goto('/');
		}
	});

	onMount(loadUsers);

	async function loadUsers() {
		try {
			const res = await apiFetch('/api/admin/users');
			if (!res.ok) throw new Error('Failed to load users');
			users = await res.json();
		} catch (e: unknown) {
			error = e instanceof Error ? e.message : 'Failed to load users';
		}
	}

	async function createUser() {
		error = '';
		try {
			const res = await apiFetch('/api/admin/users', {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					username: newUsername,
					password: newPassword,
					role: newRole
				})
			});
			if (!res.ok) throw new Error('Failed to create user');
			showCreate = false;
			newUsername = '';
			newPassword = '';
			newRole = 'viewer';
			await loadUsers();
		} catch (e: unknown) {
			if (e instanceof Error) {
				error = e.message;
			} else {
				error = 'unknown reason while creating user';
			}
		}
	}

	function startEdit(u: User) {
		editingId = u.id;
		editRole = u.role;
		editActive = u.is_active;
	}

	async function updateUser(u: User) {
		error = '';
		try {
			const res = await apiFetch(`/api/admin/users/${u.id}`, {
				method: 'PUT',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ role: editRole, is_active: editActive })
			});
			if (!res.ok) throw new Error('Failed to update user');
			editingId = null;
			await loadUsers();
		} catch (e: unknown) {
			if (e instanceof Error) {
				error = e.message;
			} else {
				error = 'unknown error while updating user';
			}
		}
	}

	async function doResetPassword(id: string) {
		error = '';
		try {
			const res = await apiFetch(`/api/admin/users/${id}/password`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ password: resetPassword })
			});
			if (!res.ok) throw new Error('Failed to reset password');
			resetId = null;
			resetPassword = '';
		} catch (e: unknown) {
			if (e instanceof Error) {
				error = e.message;
			} else {
				error = 'unknown error while resetting password';
			}
		}
	}
</script>

<div class="page">
	<div class="page-header">
		<h1>User Management</h1>
		<Button.Root class="btn btn-primary" onclick={() => (showCreate = !showCreate)}>
			{showCreate ? 'Cancel' : '+ Create User'}
		</Button.Root>
	</div>

	{#if error}
		<div class="notification error">
			<span class="notif-icon">✕</span>
			<span>{error}</span>
			<Button.Root class="btn-ghost" onclick={() => (error = '')}>Dismiss</Button.Root>
		</div>
	{/if}

	<Collapsible.Root bind:open={showCreate}>
		<Collapsible.Content class="create-panel">
			<form
				onsubmit={(e) => {
					e.preventDefault();
					createUser();
				}}
				class="create-form"
			>
				<div class="field">
					<label for="new-username">Username</label>
					<input
						id="new-username"
						type="text"
						placeholder="Enter username"
						bind:value={newUsername}
						required
					/>
				</div>
				<div class="field">
					<label for="new-password">Password</label>
					<input
						id="new-password"
						type="password"
						placeholder="Enter password"
						bind:value={newPassword}
						required
					/>
				</div>
				<div class="field">
					<span class="field-label">Role</span>
					<Select.Root type="single" bind:value={newRole}>
						<Select.Trigger class="select-trigger">
							<span>{newRole}</span>
							<svg
								class="select-chevron"
								xmlns="http://www.w3.org/2000/svg"
								width="14"
								height="14"
								viewBox="0 0 24 24"
								fill="none"
								stroke="currentColor"
								stroke-width="2"><polyline points="6 9 12 15 18 9" /></svg
							>
						</Select.Trigger>
						<Select.Portal>
							<Select.Content class="select-content" sideOffset={4}>
								{#each roles as r (r)}
									<Select.Item class="select-item" value={r} label={r}>
										{r}
									</Select.Item>
								{/each}
							</Select.Content>
						</Select.Portal>
					</Select.Root>
				</div>
				<div class="form-actions">
					<Button.Root type="submit" class="btn btn-primary">Create</Button.Root>
					<Button.Root class="btn btn-ghost" onclick={() => (showCreate = false)}
						>Cancel</Button.Root
					>
				</div>
			</form>
		</Collapsible.Content>
	</Collapsible.Root>

	<div class="table-wrap">
		<table>
			<thead>
				<tr>
					<th>Username</th>
					<th>Role</th>
					<th>Active</th>
					<th>Last Login</th>
					<th>Actions</th>
				</tr>
			</thead>
			<tbody>
				{#each users as u (u.id)}
					<tr>
						<td class="cell-username">{u.username}</td>
						<td>
							{#if editingId === u.id}
								<Select.Root type="single" bind:value={editRole}>
									<Select.Trigger class="select-trigger select-sm">
										<span>{editRole}</span>
										<svg
											class="select-chevron"
											xmlns="http://www.w3.org/2000/svg"
											width="12"
											height="12"
											viewBox="0 0 24 24"
											fill="none"
											stroke="currentColor"
											stroke-width="2"><polyline points="6 9 12 15 18 9" /></svg
										>
									</Select.Trigger>
									<Select.Portal>
										<Select.Content class="select-content" sideOffset={4}>
											{#each roles as r (r)}
												<Select.Item class="select-item" value={r} label={r}>
													{r}
												</Select.Item>
											{/each}
										</Select.Content>
									</Select.Portal>
								</Select.Root>
							{:else}
								<span class="tag">{u.role}</span>
							{/if}
						</td>
						<td>
							{#if editingId === u.id}
								<div class="switch-cell">
									<Switch.Root class="switch-root" bind:checked={editActive}>
										<Switch.Thumb class="switch-thumb" />
									</Switch.Root>
									<span class="switch-label">{editActive ? 'On' : 'Off'}</span>
								</div>
							{:else}
								<span class="status-dot" class:active={u.is_active}></span>
								{u.is_active ? 'Yes' : 'No'}
							{/if}
						</td>
						<td class="cell-date">
							{u.last_login ? new Date(u.last_login).toLocaleString() : '—'}
						</td>
						<td class="cell-actions">
							{#if editingId === u.id}
								<Button.Root class="btn btn-primary btn-sm" onclick={() => updateUser(u)}
									>Save</Button.Root
								>
								<Button.Root class="btn btn-ghost btn-sm" onclick={() => (editingId = null)}
									>Cancel</Button.Root
								>
							{:else}
								<Button.Root class="btn btn-tertiary btn-sm" onclick={() => startEdit(u)}
									>Edit</Button.Root
								>
							{/if}

							<Separator.Root class="action-sep" orientation="vertical" />

							{#if resetId === u.id}
								<form
									onsubmit={(e) => {
										e.preventDefault();
										doResetPassword(u.id);
									}}
									class="inline-form"
								>
									<input
										type="password"
										placeholder="New password"
										bind:value={resetPassword}
										required
									/>
									<Button.Root type="submit" class="btn btn-primary btn-sm">Set</Button.Root>
									<Button.Root class="btn btn-ghost btn-sm" onclick={() => (resetId = null)}
										>Cancel</Button.Root
									>
								</form>
							{:else}
								<Button.Root class="btn btn-ghost btn-sm" onclick={() => (resetId = u.id)}
									>Reset Password</Button.Root
								>
							{/if}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
</div>

<style>
	/* ── Page ── */
	.page {
		font-family: var(--font-sans);
		color: var(--text-primary);
	}

	.page-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: var(--space-6);
	}

	h1 {
		font-size: var(--text-xl);
		font-weight: var(--weight-semibold);
		letter-spacing: var(--tracking-tight);
		line-height: var(--leading-tight);
		margin: 0;
	}

	/* ── Notification ── */
	.notification {
		display: flex;
		align-items: center;
		gap: var(--space-4);
		padding: var(--space-4) var(--space-5);
		margin-bottom: var(--space-6);
		font-size: var(--text-sm);
		line-height: var(--leading-normal);
	}

	.notification.error {
		background: var(--notification-error-bg);
		border-left: calc(var(--border-width-heavy) * 1px) solid var(--notification-error-border);
		color: var(--text-primary);
	}

	.notif-icon {
		font-weight: var(--weight-bold);
		flex-shrink: 0;
	}

	/* ── Buttons (global — bits-ui renders with forwarded classes) ── */
	:global(.btn) {
		all: unset;
		display: inline-flex;
		align-items: center;
		gap: var(--space-3);
		height: calc(var(--size-input-md) * 1px);
		padding: 0 var(--space-5);
		font-family: var(--font-sans);
		font-size: var(--text-sm);
		font-weight: var(--weight-medium);
		letter-spacing: var(--tracking-wide);
		cursor: pointer;
		border-radius: var(--radius-none);
		box-sizing: border-box;
		transition:
			background var(--duration-fast) var(--easing-default),
			color var(--duration-fast) var(--easing-default),
			border-color var(--duration-fast) var(--easing-default);
		white-space: nowrap;
	}

	:global(.btn-sm) {
		height: calc(var(--size-input-sm) * 1px);
		padding: 0 var(--space-4);
		font-size: var(--text-xs);
	}

	:global(.btn-primary) {
		background: var(--interactive-primary);
		color: #fff;
	}
	:global(.btn-primary:hover) {
		background: var(--interactive-active);
	}

	:global(.btn-tertiary) {
		background: transparent;
		color: var(--interactive-primary);
		border: calc(var(--border-width-thin) * 1px) solid var(--interactive-primary);
	}
	:global(.btn-tertiary:hover) {
		background: var(--surface-raised);
	}

	:global(.btn-ghost) {
		all: unset;
		cursor: pointer;
		color: var(--interactive-primary);
		font-family: var(--font-sans);
		font-size: var(--text-sm);
		font-weight: var(--weight-medium);
		letter-spacing: var(--tracking-wide);
		padding: 0 var(--space-3);
		transition: color var(--duration-fast) var(--easing-default);
	}
	:global(.btn-ghost:hover) {
		color: var(--interactive-active);
	}

	/* ── Collapsible create panel ── */
	:global(.create-panel) {
		margin-bottom: var(--space-6);
	}

	.create-form {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-5);
		padding: var(--space-6);
		background: var(--surface-panel);
		border: calc(var(--border-width-thin) * 1px) solid var(--surface-border);
		border-radius: var(--radius-md);
	}

	.field {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		flex: 1;
		min-width: 140px;
	}

	.field-label,
	.field label {
		font-size: var(--text-xs);
		font-weight: var(--weight-medium);
		color: var(--text-secondary);
		letter-spacing: var(--tracking-wide);
		text-transform: uppercase;
	}

	.form-actions {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		flex-basis: 100%;
	}

	/* ── Inputs ── */
	input[type='text'],
	input[type='password'] {
		font-family: var(--font-sans);
		font-size: var(--text-base);
		line-height: var(--leading-normal);
		height: calc(var(--size-input-md) * 1px);
		padding: 0 var(--space-5);
		border: calc(var(--border-width-thin) * 1px) solid var(--surface-border);
		border-radius: var(--radius-none);
		background: var(--surface-base);
		color: var(--text-primary);
		outline: none;
		box-sizing: border-box;
		transition:
			border-color var(--duration-normal) var(--easing-default),
			box-shadow var(--duration-normal) var(--easing-default);
	}

	input[type='text']:focus,
	input[type='password']:focus {
		border-color: var(--interactive-focus);
		box-shadow: 0 0 0 1px var(--interactive-focus);
	}

	input::placeholder {
		color: var(--text-muted);
	}

	/* ── Select (bits-ui) ── */
	:global(.select-trigger) {
		all: unset;
		display: inline-flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-3);
		height: calc(var(--size-input-md) * 1px);
		padding: 0 var(--space-5);
		min-width: 120px;
		font-family: var(--font-sans);
		font-size: var(--text-base);
		color: var(--text-primary);
		background: var(--surface-base);
		border: calc(var(--border-width-thin) * 1px) solid var(--surface-border);
		border-radius: var(--radius-none);
		box-sizing: border-box;
		cursor: pointer;
		transition:
			border-color var(--duration-normal) var(--easing-default),
			box-shadow var(--duration-normal) var(--easing-default);
		text-transform: capitalize;
	}

	:global(.select-trigger:focus),
	:global(.select-trigger[data-state='open']) {
		border-color: var(--interactive-focus);
		box-shadow: 0 0 0 1px var(--interactive-focus);
	}

	:global(.select-trigger.select-sm) {
		height: calc(var(--size-input-sm) * 1px);
		font-size: var(--text-sm);
		padding: 0 var(--space-4);
		min-width: 100px;
	}

	:global(.select-chevron) {
		color: var(--text-muted);
		flex-shrink: 0;
		transition: transform var(--duration-fast) var(--easing-default);
	}

	:global([data-state='open'] .select-chevron) {
		transform: rotate(180deg);
	}

	:global(.select-content) {
		background: var(--surface-panel);
		border: calc(var(--border-width-thin) * 1px) solid var(--surface-border);
		border-radius: var(--radius-md);
		box-shadow: var(--shadow-md);
		padding: var(--space-2) 0;
		z-index: 50;
		min-width: var(--bits-select-anchor-width);
		overflow: hidden;
	}

	:global(.select-item) {
		all: unset;
		display: flex;
		align-items: center;
		padding: var(--space-3) var(--space-5);
		font-family: var(--font-sans);
		font-size: var(--text-sm);
		color: var(--text-primary);
		cursor: pointer;
		transition: background var(--duration-fast) var(--easing-default);
		text-transform: capitalize;
	}

	:global(.select-item[data-highlighted]) {
		background: var(--surface-raised);
		outline: none;
	}

	:global(.select-item[data-state='checked']) {
		background: var(--surface-overlay);
		font-weight: var(--weight-medium);
	}

	/* ── Switch (bits-ui) ── */
	.switch-cell {
		display: flex;
		align-items: center;
		gap: var(--space-3);
	}

	.switch-label {
		font-size: var(--text-xs);
		color: var(--text-secondary);
		font-weight: var(--weight-medium);
		letter-spacing: var(--tracking-wide);
	}

	:global(.switch-root) {
		all: unset;
		width: var(--space-8);
		height: var(--space-6);
		border-radius: var(--radius-full);
		background: var(--surface-border);
		position: relative;
		cursor: pointer;
		transition: background var(--duration-fast) var(--easing-default);
		flex-shrink: 0;
	}

	:global(.switch-root[data-state='checked']) {
		background: var(--interactive-primary);
	}

	:global(.switch-thumb) {
		display: block;
		position: absolute;
		top: var(--space-1);
		left: var(--space-1);
		width: 20px;
		height: 20px;
		border-radius: var(--radius-full);
		background: #fff;
		box-shadow: var(--shadow-sm);
		transition: left var(--duration-fast) var(--easing-default);
	}

	:global(.switch-root[data-state='checked'] .switch-thumb) {
		left: calc(var(--space-8) - 20px - var(--space-1));
	}

	/* ── Separator ── */
	:global(.action-sep) {
		width: calc(var(--border-width-thin) * 1px);
		height: var(--space-5);
		background: var(--surface-border);
		flex-shrink: 0;
	}

	/* ── Table ── */
	.table-wrap {
		border: calc(var(--border-width-thin) * 1px) solid var(--surface-border);
		border-radius: var(--radius-md);
		overflow: hidden;
		background: var(--surface-panel);
	}

	table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--text-sm);
		line-height: var(--leading-normal);
	}

	th {
		text-align: left;
		padding: var(--space-4) var(--space-5);
		font-size: var(--text-xs);
		font-weight: var(--weight-semibold);
		letter-spacing: var(--tracking-wide);
		text-transform: uppercase;
		color: var(--text-secondary);
		background: var(--surface-step);
		border-bottom: calc(var(--border-width-thick) * 1px) solid var(--surface-border);
	}

	td {
		padding: var(--space-4) var(--space-5);
		border-bottom: calc(var(--border-width-thin) * 1px) solid var(--surface-border);
		vertical-align: middle;
	}

	tr:last-child td {
		border-bottom: none;
	}

	.cell-username {
		font-family: var(--font-mono);
		font-weight: var(--weight-medium);
	}

	.cell-date {
		font-family: var(--font-mono);
		font-size: var(--text-xs);
		color: var(--text-secondary);
	}

	.cell-actions {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		flex-wrap: wrap;
	}

	/* ── Tag ── */
	.tag {
		display: inline-flex;
		align-items: center;
		height: var(--space-6);
		padding: 0 var(--space-3);
		font-size: var(--text-xs);
		font-weight: var(--weight-medium);
		letter-spacing: var(--tracking-wide);
		background: var(--tag-blue-bg);
		color: var(--tag-blue-text);
		border-radius: var(--radius-sm);
		text-transform: capitalize;
	}

	/* ── Status dot ── */
	.status-dot {
		display: inline-block;
		width: var(--space-3);
		height: var(--space-3);
		border-radius: var(--radius-full);
		background: var(--status-stopped);
		margin-right: var(--space-2);
		vertical-align: middle;
	}

	.status-dot.active {
		background: var(--status-running);
	}

	/* ── Inline form (password reset) ── */
	.inline-form {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
	}

	.inline-form input {
		height: calc(var(--size-input-sm) * 1px);
		width: 150px;
		font-size: var(--text-sm);
		padding: 0 var(--space-4);
	}
</style>
