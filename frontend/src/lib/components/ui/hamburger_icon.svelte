<!-- HamburgerIcon.svelte -->
<script lang="ts">
	let { open = false, onclick }: { open?: boolean; onclick?: () => void } = $props();
</script>

<button {onclick} class="hamburger-icon" aria-label="Toggle menu">
	<svg viewBox="0 0 24 24" width="24" height="24">
		<line class="top" x1="5" y1="7" x2="18" y2="7" class:open />
		<line class="mid" x1="5" y1="12" x2="18" y2="12" class:open />
		<line class="bot" x1="5" y1="17" x2="18" y2="17" class:open />
	</svg>
</button>

<style>
	.hamburger-icon {
		background: none;
		border: none;
		cursor: pointer;
		padding: 0.25rem;
		display: flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
	}

	svg line {
		stroke: var(--gray-300);
		stroke-width: 3;
		stroke-linecap: round;
		transform-origin: center;
		transition:
			transform 0.2s ease,
			opacity 0.2s ease;
	}

	svg:hover line {
		stroke: var(--gray-600);
	}

	/* top line → rotates to \ */
	.top {
		transform: none;
	}
	.top.open {
		transform: translate(-3px, 4px) rotate(45deg);
	}

	/* mid line → fades out */
	.mid {
		opacity: 1;
	}
	.mid.open {
		opacity: 0;
	}

	/* bot line → rotates to / */
	.bot {
		transform: none;
	}
	.bot.open {
		transform: translate(-3px, -4px) rotate(-45deg);
	}
</style>
