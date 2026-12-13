<script lang="ts" generics="T extends string">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import { hrefWith } from './utils.ts';

	let {
		title,
		label,
		tabs,
		children
	}: {
		title: string;
		label: string;
		tabs: { value: T; label: string; count?: number }[];
		children: Snippet<[T]>;
	} = $props();

	const tab = $derived(
		(tabs.find((t) => t.value === page.url.searchParams.get('tab')) ?? tabs[0]).value
	);
</script>

<svelte:head>
	<title>{title} · cellnoor</title>
</svelte:head>

<div class="details">
	<h1 class="title">{title}</h1>

	<div class="stack">
		<nav
			class="tab-list"
			aria-label={label}
			data-sveltekit-replacestate
			data-sveltekit-reset="false"
		>
			{#each tabs as t (t.value)}
				<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
				<a
					class="tab"
					href={hrefWith(page.url, 'tab', t.value, tabs[0].value)}
					aria-current={t.value === tab ? 'page' : undefined}
				>
					{t.label}
					{#if t.count !== undefined}
						<span class="count">{t.count}</span>
					{/if}
				</a>
			{/each}
		</nav>

		{@render children(tab)}
	</div>
</div>

<style>
	.details {
		display: flex;
		flex-direction: column;
		gap: var(--space-xl);
	}
</style>
