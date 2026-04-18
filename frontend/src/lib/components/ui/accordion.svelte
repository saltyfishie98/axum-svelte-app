<script lang="ts">
	import { Accordion } from 'bits-ui';
	import { slide } from 'svelte/transition';

	export type AccordionItem = {
		value: string;
		title: string;
		description: string;
	};

	type Props = {
		multiple?: boolean;
		items?: AccordionItem[];
	};

	let {
		multiple = false,
		items = [
			{ value: 'item-1', title: 'Item 1', description: '...' },
			{ value: 'item-2', title: 'Item 2', description: '...' },
			{ value: 'item-3', title: 'Item 3', description: '...' }
		]
	}: Props = $props();
</script>

<Accordion.Root type={multiple ? 'multiple' : 'single'}>
	{#snippet child({ props })}
		<div {...props} class="accordion">
			{#each items as item (item.value)}
				<Accordion.Item value={item.value}>
					{#snippet child({ props: itemProps })}
						<div {...itemProps} class="accordion-item">
							<Accordion.Header>
								<Accordion.Trigger>
									{#snippet child({ props: triggerProps })}
										<button {...triggerProps} class="accordion-trigger">
											<span>{item.title}</span>
											<svg
												class="chevron"
												xmlns="http://www.w3.org/2000/svg"
												width="16"
												height="16"
												viewBox="0 0 24 24"
												fill="none"
												stroke="currentColor"
												stroke-width="2"
											>
												<path d="m6 9 6 6 6-6" />
											</svg>
										</button>
									{/snippet}
								</Accordion.Trigger>
							</Accordion.Header>
							<Accordion.Content forceMount>
								{#snippet child({ props: contentProps, open })}
									{#if open}
										<div
											{...contentProps}
											class="accordion-content"
											transition:slide={{ duration: 200 }}
										>
											<p>{item.description}</p>
										</div>
									{/if}
								{/snippet}
							</Accordion.Content>
						</div>
					{/snippet}
				</Accordion.Item>
			{/each}
		</div>
	{/snippet}
</Accordion.Root>

<style>
	.accordion {
		border: 1px solid #e2e8f0;
		border-radius: var(--radius-lg);
		overflow: hidden;
		width: 100%;
	}

	/* .accordion-item + .accordion-item {
		border-top: 1px solid #e2e8f0;
	} */

	.accordion-trigger {
		all: unset;
		display: flex;
		align-items: center;
		justify-content: space-between;
		width: 100%;
		padding: 1rem 1.25rem;
		font-size: 0.95rem;
		font-weight: 500;
		cursor: pointer;
		transition: background 0.15s;
		box-sizing: border-box;
	}

	.accordion-trigger:hover {
		background: #f8fafc;
	}

	.chevron {
		flex-shrink: 0;
		transition: transform 0.2s ease;
		color: #94a3b8;
	}

	.accordion-trigger[data-state='open'] .chevron {
		transform: rotate(180deg);
	}

	.accordion-content {
		overflow: hidden;
	}

	.accordion-content p {
		margin: 0;
		padding: 0 1.25rem 1rem;
		font-size: 0.9rem;
		color: #64748b;
		line-height: 1.6;
	}
</style>
