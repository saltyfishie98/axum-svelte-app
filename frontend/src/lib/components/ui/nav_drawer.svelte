<!-- nav_drawer.svelte -->
<script lang="ts">
	import { untrack, type Snippet } from 'svelte';
	import { page } from '$app/state';
	import { shortcut } from '@svelte-put/shortcut';

	type Props = {
		header?: Snippet<[boolean]>;
		nav?: Snippet<[boolean]>;
		footer?: Snippet<[boolean]>;
		children?: Snippet;
		hidden?: boolean;
		opened?: boolean;
		pinned?: boolean;
	};

	let {
		header,
		nav,
		footer,
		children,
		hidden = false,
		opened = $bindable(undefined),
		pinned = $bindable(undefined)
	}: Props = $props();

	let _opened = $state(false);
	let _pinned = $state(false);

	let isOpen = $derived(opened ?? _opened);
	let isPinned = $derived(pinned ?? _pinned);

	let pinning = $state(false);

	// detect pin changes
	$effect(() => {
		// eslint-disable-next-line @typescript-eslint/no-unused-expressions
		isPinned;
		untrack(() => {
			pinning = true;
			requestAnimationFrame(() => (pinning = false));
		});
	});

	$effect(() => {
		// eslint-disable-next-line @typescript-eslint/no-unused-expressions
		page.url.pathname;
		untrack(() => {
			if (!isPinned) setDrawer(false);
		});
	});

	function setDrawer(val: boolean) {
		if (opened !== undefined) opened = val;
		else _opened = val;
	}

	function setPinned(val: boolean) {
		if (pinned !== undefined) pinned = val;
		else _pinned = val;
	}
</script>

<div class="root">
	{#if !hidden}
		<aside
			use:shortcut={{ trigger: { key: 'Escape', callback: () => setDrawer(false) } }}
			class="drawer"
			class:isOpen
			class:pinning
		>
			<div class="nav-drawer_header">
				{#if opened === undefined}
					<button onclick={() => setDrawer(!isOpen)}>☰</button>
				{/if}

				{@render header?.(isOpen)}

				{#if pinned === undefined && isOpen}
					<button
						onclick={() => setPinned(!isPinned)}
						style={isPinned ? 'text-decoration: line-through; opacity: 0.7;' : ''}
					>
						📌
					</button>
				{/if}
			</div>
			<div class="nav-drawer_menu">{@render nav?.(isOpen)}</div>
			<div class="nav-drawer_footer">{@render footer?.(isOpen)}</div>
		</aside>

		<div class="layout" class:shifted={isOpen && !isPinned} class:pinned={isPinned} class:pinning>
			{#if isOpen && !isPinned}
				<button class="backdrop" onclick={() => setDrawer(false)} aria-label="Close menu"></button>
			{/if}
			<main>{@render children?.()}</main>
		</div>
	{:else}
		{@render children?.()}
	{/if}
</div>

<style>
	.root {
		display: flex;
		min-height: 100vh;
	}

	.drawer {
		position: sticky;
		top: 0;
		height: 100vh;
		width: calc(var(--size-nav-collapsed) * 1px);
		flex-shrink: 0;
		background: var(--nav-bg);
		display: flex;
		flex-direction: column;
		color: var(--nav-text);
		overflow: hidden;
		transition: width var(--duration-slow) var(--easing-default);
		z-index: 10;
		border-right: var(--border-width-thin) solid var(--nav-border);
	}

	.drawer.isOpen {
		width: calc(var(--size-nav-width) * 1px);
	}

	.drawer.pinning {
		transition: none;
	}

	.nav-drawer_header {
		display: flex;
		align-items: center;
		height: calc(var(--size-header-height) * 1px);
		flex-shrink: 0;
		border-bottom: var(--border-width-thin) solid var(--nav-border);
		overflow: hidden;
	}

	.nav-drawer_header button {
		background: none;
		border: none;
		color: var(--nav-text);
		font-size: var(--text-lg);
		cursor: pointer;
		padding: var(--space-2) var(--space-4);
		line-height: 1;
		flex-shrink: 0;
		transition: color var(--duration-normal) var(--easing-default);
	}

	.nav-drawer_header button:hover {
		color: var(--nav-text-active);
	}

	.nav-drawer_menu {
		flex: 1;
		display: flex;
		flex-direction: column;
		overflow-y: auto;
		overflow-x: hidden;
		scrollbar-width: thin;
		scrollbar-color: var(--nav-border) transparent;
	}

	.nav-drawer_footer {
		padding: var(--space-4);
		border-top: var(--border-width-thin) solid var(--nav-border);
		flex-shrink: 0;
		display: flex;
		align-items: center;
		flex-direction: column;
		gap: var(--space-3);
	}

	.layout {
		position: fixed;
		top: 0;
		left: calc(var(--size-nav-collapsed) * 1px);
		right: 0;
		bottom: 0;
		overflow-y: auto;
		padding: var(--space-6);
		background: var(--surface-base);
		transition: transform var(--duration-slow) var(--easing-default);
		scrollbar-width: thin;
		scrollbar-color: var(--surface-border) transparent;
	}

	.layout.pinning {
		transition: none;
	}

	.layout.shifted {
		transform: translateX(calc((var(--size-nav-width) - var(--size-nav-collapsed)) * 1px));
	}

	.layout.pinned {
		position: relative;
		left: unset;
		right: unset;
		bottom: unset;
		top: unset;
		flex: 1;
		transform: none;
		overflow-y: visible;
	}

	.backdrop {
		all: unset;
		position: absolute;
		inset: 0;
		z-index: 99;
		cursor: default;
		/* background: color-mix(in srgb, var(--nav-bg) 100%, transparent); */
	}
</style>
