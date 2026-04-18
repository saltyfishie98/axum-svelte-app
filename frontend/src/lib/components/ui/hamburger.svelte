<script lang="ts">
	import { Collapsible } from 'bits-ui';
	import { slide } from 'svelte/transition';

	type NavItem = { label: string; href: string };

	type Props = {
		items?: NavItem[];
	};

	let {
		items = [
			{ label: 'Dashboard', href: '/dashboard' },
			{ label: 'Alarms', href: '/alarms' },
			{ label: 'Reports', href: '/reports' },
			{ label: 'Settings', href: '/settings' }
		]
	}: Props = $props();
</script>

<nav class="navbar">
	<Collapsible.Root>
		<Collapsible.Trigger>
			{#snippet child({ props })}
				<button {...props} class="hamburger" aria-label="Toggle menu">
					<span class="bar"></span>
					<span class="bar"></span>
					<span class="bar"></span>
				</button>
			{/snippet}
		</Collapsible.Trigger>

		<Collapsible.Content forceMount>
			{#snippet child({ props, open })}
				{#if open}
					<div {...props} class="menu" transition:slide={{ duration: 200 }}>
						{#each items as item (item.label)}
							<a href={item.href} class="menu-item">{item.label}</a>
						{/each}
					</div>
				{/if}
			{/snippet}
		</Collapsible.Content>
	</Collapsible.Root>
</nav>

<style>
	.navbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0 1rem;
		height: 3.5rem;
		border-bottom: 1px solid var(--color-border);
		position: relative;
	}

	.brand {
		font-weight: 600;
		font-size: 1rem;
		text-decoration: none;
		color: inherit;
	}

	.hamburger {
		/* all: unset; */
		display: flex;
		flex-direction: column;
		gap: 5px;
		cursor: pointer;
		padding: 0.5rem;
	}

	.bar {
		display: block;
		width: 22px;
		height: 2px;
		background: currentColor;
		border-radius: 2px;
		transition:
			transform 0.2s ease,
			opacity 0.2s ease;
	}

	/* animate bars when open */
	:global([data-state='open']) .bar:nth-child(1) {
		transform: translateY(7px) rotate(45deg);
	}
	:global([data-state='open']) .bar:nth-child(2) {
		opacity: 0;
	}
	:global([data-state='open']) .bar:nth-child(3) {
		transform: translateY(-7px) rotate(-45deg);
	}

	.menu {
		position: absolute;
		top: 3.5rem;
		/* left: 0; */
		/* right: 0; */
		background: white;
		border-bottom: 1px solid var(--color-border);
		display: flex;
		flex-direction: column;
		z-index: 50;
		overflow: hidden;
		background-color: red;
	}

	.menu-item {
		padding: 0.875rem 1.25rem;
		text-decoration: none;
		color: inherit;
		font-size: 0.95rem;
		border-top: 1px solid var(--color-border);
		transition: background 0.15s;
		/* background-color: gray; */
	}

	.menu-item:hover {
		background: #f8fafc;
	}
</style>
