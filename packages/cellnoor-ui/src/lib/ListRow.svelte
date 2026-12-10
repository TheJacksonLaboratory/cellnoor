<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLInputAttributes } from 'svelte/elements';
	import type { ResolvedPathname } from '$app/types';

	let {
		title,
		href,
		subtitle,
		subtitleHref,
		checked = $bindable(),
		checkbox,
		children
	}: {
		title: string;
		href?: ResolvedPathname;
		subtitle?: string;
		subtitleHref?: ResolvedPathname;
		checked?: boolean;
		checkbox?: Pick<HTMLInputAttributes, 'form' | 'name' | 'value'>;
		children?: Snippet;
	} = $props();
</script>

<li>
	{#if checked !== undefined}
		<input type="checkbox" aria-label="Select {title}" bind:checked {...checkbox} />
	{/if}
	<div class="stack">
		<div>
			{#if href}
				<a class="heading" {href}>{title}</a>
			{:else}
				<span class="heading">{title}</span>
			{/if}
			{#if subtitle}
				<a class="subtitle" href={subtitleHref}>{subtitle}</a>
			{/if}
		</div>
		{@render children?.()}
	</div>
</li>

<style>
	li {
		display: grid;
		grid-template-columns: auto 1fr;
		align-items: baseline;
		gap: var(--space-md);
		padding-block: var(--space-md);
		overflow-wrap: anywhere;

		&:first-child {
			padding-block-start: 0;
		}
	}

	.subtitle {
		margin-inline-start: var(--space-sm);
		padding-inline-start: var(--space-sm);
		border-inline-start: 1px solid var(--color-border);
		font-size: var(--text-sm);
	}
</style>
