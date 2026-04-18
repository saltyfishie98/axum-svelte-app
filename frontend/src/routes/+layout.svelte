<script lang="ts">
	import '$lib/styles/tokens.css';
	import { isAuthenticated, user, logout, init } from '$lib/stores/auth';
	import { page } from '$app/state';
	import { onMount, untrack } from 'svelte';
	import { Avatar, Button, Collapsible } from 'bits-ui';
	import NavDrawer from '$lib/components/ui/nav_drawer.svelte';
	import HamburgerIcon from '$lib/components/ui/hamburger_icon.svelte';
	import ThemeToggle from '$lib/components/ui/theme_toggle.svelte';

	let { children } = $props();

	let dark = $state(false);
	let ready = $state(false);
	let openNav = $state(false);
	let pinned = $state(false);
	let adminOpen = $state(false);
	let hideNav = $derived(page.url.pathname === '/login' || !!page.url.pathname.match('/dev'));

	onMount(async () => {
		await init();
		ready = true;

		const storedTheme = localStorage.getItem('theme');
		if (storedTheme) {
			dark = storedTheme === 'dark';
		} else {
			dark = window.matchMedia('(prefers-color-scheme: dark)').matches;
		}

		const storedNavPinned = localStorage.getItem('nav-pinned');
		if (storedNavPinned) {
			pinned = storedNavPinned === 'true';
			if (pinned) openNav = true;
		} else {
			pinned = false;
		}
	});

	$effect(() => {
		if (!openNav) adminOpen = false;
	});

	$effect(() => {
		if (!ready) return;
		localStorage.setItem('nav-pinned', pinned.toString());
	});

	$effect(() => {
		if (!ready) return;
		const theme = dark ? 'dark' : 'light';
		document.documentElement.dataset.theme = theme;
		localStorage.setItem('theme', theme);
	});

	$effect(() => {
		if (
			ready &&
			!$isAuthenticated &&
			page.url.pathname !== '/login' &&
			!page.url.pathname.match('/dev')
		) {
			untrack(() => {
				window.location.href = '/login';
			});
		}
	});
</script>

<NavDrawer bind:pinned bind:opened={openNav} hidden={hideNav}>
	{#snippet header(isOpen)}
		<div class="nav-header" class:expanded={isOpen}>
			<HamburgerIcon open={isOpen} onclick={() => (openNav = !openNav)} />
			{#if isOpen}
				<div class="logo-panel">
					<h1 class="logo">My App</h1>
					<div class="controls">
						<ThemeToggle bind:dark />
						<button onclick={() => (pinned = !pinned)}>
							<svg
								xmlns="http://www.w3.org/2000/svg"
								width="16"
								height="16"
								viewBox="0 0 24 24"
								fill="none"
								stroke="currentColor"
								stroke-width="2"
								stroke-linecap="round"
								stroke-linejoin="round"
							>
								{#if pinned}
									<!-- unpin: diagonal line through pin -->
									<line x1="2" y1="2" x2="22" y2="22" />
									<path d="M12 17v5" />
									<path d="M9 4v6l-2 4h10l-2-4V4" />
									<line x1="9" y1="4" x2="15" y2="4" />
								{:else}
									<!-- pin -->
									<path d="M12 17v5" />
									<path d="M9 4v6l-2 4h10l-2-4V4" />
									<line x1="9" y1="4" x2="15" y2="4" />
								{/if}
							</svg>
						</button>
					</div>
				</div>
			{/if}
		</div>
	{/snippet}

	{#snippet nav(isOpen)}
		<div class="nav-menu" class:expanded={isOpen}>
			<Button.Root href="/">
				<svg
					class="w-[30px] h-[30px] text-gray-800 dark:text-white icon"
					aria-hidden="true"
					xmlns="http://www.w3.org/2000/svg"
					width="24"
					height="24"
					fill="currentColor"
					viewBox="0 0 24 24"
				>
					<path
						fill-rule="evenodd"
						d="M11.293 3.293a1 1 0 0 1 1.414 0l6 6 2 2a1 1 0 0 1-1.414 1.414L19 12.414V19a2 2 0 0 1-2 2h-3a1 1 0 0 1-1-1v-3h-2v3a1 1 0 0 1-1 1H7a2 2 0 0 1-2-2v-6.586l-.293.293a1 1 0 0 1-1.414-1.414l2-2 6-6Z"
						clip-rule="evenodd"
					/>
				</svg>

				<span class="label">Home</span>
			</Button.Root>
			{#if $user?.role === 'admin' || $user?.role === 'superadmin'}
				<Collapsible.Root bind:open={adminOpen}>
					<Collapsible.Trigger
						onclick={() => {
							if (!isOpen) openNav = true;
						}}
					>
						<svg
							class="w-[30px] h-[30px] text-gray-800 dark:text-white icon"
							aria-hidden="true"
							xmlns="http://www.w3.org/2000/svg"
							width="24"
							height="24"
							fill="currentColor"
							viewBox="0 0 24 24"
						>
							<path
								d="M5 13.17a3.001 3.001 0 0 0 0 5.66V20a1 1 0 1 0 2 0v-1.17a3.001 3.001 0 0 0 0-5.66V4a1 1 0 0 0-2 0v9.17ZM11 20v-9.17a3.001 3.001 0 0 1 0-5.66V4a1 1 0 1 1 2 0v1.17a3.001 3.001 0 0 1 0 5.66V20a1 1 0 1 1-2 0Zm6-1.17V20a1 1 0 1 0 2 0v-1.17a3.001 3.001 0 0 0 0-5.66V4a1 1 0 1 0-2 0v9.17a3.001 3.001 0 0 0 0 5.66Z"
							/>
						</svg>

						<span class="label">Admin</span>
					</Collapsible.Trigger>

					<Collapsible.Content>
						<Button.Root href="/admin/users">User Management</Button.Root>
					</Collapsible.Content>
				</Collapsible.Root>
			{/if}
		</div>
	{/snippet}

	{#snippet footer(isOpen)}
		<div class="nav-footer" class:expanded={isOpen}>
			<Button.Root class="user-profile" href="/profile">
				<Avatar.Root>
					<Avatar.Fallback>HB</Avatar.Fallback>
				</Avatar.Root>
				<span class="user-info">{$user?.username} ({$user?.role})</span>
			</Button.Root>
			<Button.Root
				class="logout"
				onclick={() => {
					logout();
					window.location.href = '/login';
				}}
			>
				<svg
					xmlns="http://www.w3.org/2000/svg"
					width="18"
					height="18"
					viewBox="0 0 24 24"
					fill="none"
					stroke="currentColor"
					stroke-width="2"
					stroke-linecap="round"
					stroke-linejoin="round"
				>
					<!-- door frame -->
					<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" />
					<!-- arrow -->
					<polyline points="16 17 21 12 16 7" />
					<line x1="21" y1="12" x2="9" y2="12" />
				</svg>
				<span class="label">Logout</span>
			</Button.Root>
		</div>
	{/snippet}

	{#if !ready}
		<p>Loading...</p>
	{:else if $isAuthenticated || page.url.pathname === '/login' || page.url.pathname.match('/dev')}
		{@render children()}
	{/if}
</NavDrawer>

<style>
	.controls {
		display: flex;
		align-items: center;
		gap: var(--space-1);
	}

	/* label transition */
	.label {
		white-space: nowrap;
		opacity: 0;
		max-width: 0;
		overflow: hidden;
		transition:
			opacity var(--duration-normal) var(--easing-exit),
			max-width var(--duration-slow) var(--easing-default);
		font-family: var(--font-sans);
		font-size: var(--text-sm);
		font-weight: var(--weight-medium);
		letter-spacing: var(--tracking-wide);
	}

	.expanded .label {
		opacity: 1;
		max-width: 12rem;
		transition:
			opacity var(--duration-slow) var(--easing-entrance) 100ms,
			max-width var(--duration-slow) var(--easing-default);
	}

	/* icon */
	.icon {
		flex-shrink: 0;
		width: 1.25rem;
		text-align: center;
		font-size: var(--text-base);
		line-height: 1;
	}

	/* nav items — centered when minimized */
	:global(.nav-menu [data-button-root]),
	:global(.nav-menu [data-collapsible-trigger]) {
		all: unset;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 100%;
		padding: var(--space-3) 0;
		color: var(--nav-text);
		font-size: var(--text-sm);
		font-family: var(--font-sans);
		font-weight: var(--weight-regular);
		cursor: pointer;
		box-sizing: border-box;
		transition:
			background var(--duration-fast) var(--easing-default),
			color var(--duration-fast) var(--easing-default),
			border-color var(--duration-fast) var(--easing-default);
		border-left: var(--border-width-thick) solid transparent;
		letter-spacing: var(--tracking-wide);
	}

	/* left-align when expanded */
	:global(.nav-menu.expanded [data-button-root]),
	:global(.nav-menu.expanded [data-collapsible-trigger]) {
		justify-content: flex-start;
		padding: var(--space-3) var(--space-4);
		gap: var(--space-3);
	}

	:global(.nav-menu [data-button-root]:hover),
	:global(.nav-menu [data-collapsible-trigger]:hover) {
		background: var(--nav-surface);
		color: var(--nav-text-active);
	}

	/* active page */
	:global(.nav-menu [data-button-root][aria-current='page']) {
		background: var(--nav-overlay);
		color: var(--nav-text-active);
		border-left-color: var(--nav-accent);
		font-weight: var(--weight-semibold);
	}

	/* collapsible content — indented */
	:global(.nav-menu [data-collapsible-content]) {
		border-left: var(--border-width-thick) solid var(--nav-border);
		margin-left: var(--space-5);
		background: color-mix(in srgb, var(--nav-bg) 70%, transparent);
	}

	:global(.nav-menu [data-collapsible-content] [data-button-root]) {
		font-size: var(--text-xs);
		color: var(--nav-text-muted);
		padding: var(--space-2) var(--space-4);
		border-left: none;
	}

	:global(.nav-menu [data-collapsible-content] [data-button-root]:hover) {
		color: var(--nav-text-active);
		background: var(--nav-surface);
	}

	:global(.nav-menu [data-collapsible-content] [data-button-root][aria-current='page']) {
		color: var(--nav-text-active);
		background: var(--nav-overlay);
	}

	/* header */
	.nav-header {
		display: flex;
		align-items: center;
		justify-content: center;
		height: calc(var(--size-header-height) * 1px);
		flex-shrink: 0;
		overflow: hidden;
		flex: 1;
	}

	.nav-header.expanded {
		justify-content: flex-start;
		padding: 0 var(--space-3);
		gap: var(--space-3);
	}

	.logo-panel {
		display: flex;
		align-items: center;
		justify-content: space-between;
		width: 100%;
	}

	.logo {
		font-size: var(--text-sm);
		font-weight: var(--weight-bold);
		margin: 0;
		color: var(--nav-text-active);
		letter-spacing: 0.12em;
		text-transform: uppercase;
		white-space: nowrap;
		font-family: var(--font-sans);
	}

	.logo-panel button {
		all: unset;
		cursor: pointer;
		color: var(--nav-text-muted);
		transition: color var(--duration-normal) var(--easing-default);
		display: flex;
		align-items: center;
		padding: var(--space-1);
		border-radius: var(--radius-sm);
	}

	.logo-panel button:hover {
		color: var(--nav-text-active);
	}

	/* footer */
	.nav-footer {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: var(--space-3);
		width: 100%;
	}

	.user-info {
		display: none;
		font-size: var(--text-2xs);
		color: var(--nav-text-muted);
		text-align: center;
		width: 100%;
		font-family: var(--font-mono);
		font-weight: var(--weight-medium);
		letter-spacing: var(--tracking-wide);
		text-transform: uppercase;
		padding: 0 var(--space-2);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.expanded .user-info {
		display: block;
	}

	:global(.nav-footer [data-avatar-root]) {
		min-width: 32px;
		min-height: 32px;
		max-width: 32px;
		max-height: 32px;
		border-radius: 50%;
		background: var(--nav-surface);
		display: flex;
		align-items: center;
		justify-content: center;
		overflow: hidden;
	}

	:global(.nav-footer [data-avatar-root]:hover) {
		min-width: 34px;
		min-height: 34px;
		max-width: 34px;
		max-height: 34px;
	}

	:global(.nav-footer [data-avatar-fallback]) {
		font-size: 0.75rem;
		font-weight: 600;
		color: var(--nav-text-active);
	}

	:global(.nav-footer [data-button-root].user-profile) {
		display: flex;
		align-items: center;
		transition: all var(--duration-normal) var(--easing-default);
	}
	/* :global(.nav-footer [data-button-root].user-profile:hover) {
		color: var(--nav-danger-text);
	} */

	:global(.nav-footer [data-button-root].logout) {
		all: unset;
		display: flex;
		transition: all var(--duration-normal) var(--easing-default);
	}
	:global(.nav-footer [data-button-root].logout:hover) {
		color: var(--nav-danger-text);
	}

	:global(.nav-footer.expanded [data-button-root].logout) {
		all: unset;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: var(--space-3);
		width: 100%;
		padding: var(--space-3) var(--space-4);
		background: transparent;
		color: var(--nav-text-muted);
		border: var(--border-width-thin) solid var(--nav-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-sm);
		font-family: var(--font-sans);
		font-weight: var(--weight-medium);
		cursor: pointer;
		transition: all var(--duration-normal) var(--easing-default);
		box-sizing: border-box;
		letter-spacing: var(--tracking-wide);
	}

	:global(.nav-footer.expanded [data-button-root].logout:hover) {
		background: var(--nav-danger-bg);
		border-color: var(--nav-danger-border);
		color: var(--nav-danger-text);
	}

	:global(.nav-footer [data-button-root].logout svg) {
		transition: transform var(--duration-slow) var(--easing-default);
	}

	:global(.nav-footer [data-button-root]:hover svg) {
		transform: translateX(var(--space-1));
	}
</style>
