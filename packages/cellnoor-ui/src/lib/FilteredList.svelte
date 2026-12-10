<script lang="ts">
	import { tick, type Snippet } from 'svelte';
	import { setFormSubmissionFn } from './filters/context.ts';
	import SidebarLayout from './SidebarLayout.svelte';
	import { page } from '$app/state';

	let {
		title,
		noun,
		actions,
		toolbar,
		filters,
		children,
		limit,
		count
	}: {
		title: string;
		noun: { singular: string; plural?: string };
		actions?: Snippet;
		toolbar?: Snippet;
		filters: Snippet;
		children: Snippet;
		limit: number | null;
		count: number;
	} = $props();

	function withLimit(limit: number) {
		// eslint-disable-next-line svelte/prefer-svelte-reactivity -- local to this call; nothing reads it reactively
		const params = new URLSearchParams(page.url.search);
		params.set('limit', String(limit));
		return `?${params}`;
	}

	let form: HTMLFormElement;
	setFormSubmissionFn(async () => {
		await tick();
		form.requestSubmit();
	});
</script>

<svelte:head>
	<title>{title} · cellnoor</title>
</svelte:head>

<SidebarLayout>
	{#snippet sidebar()}
		{@render actions?.()}
		<search class="stack" aria-labelledby="filters-label">
			<header class="cluster">
				<span class="subheading" id="filters-label">Filters</span>
				<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
				<a class="button" href="?">Clear all</a>
			</header>
			<form class="stack" bind:this={form} data-sveltekit-reset="false">
				{@render filters()}
			</form>
		</search>
	{/snippet}

	<header class="cluster">
		<h1 class="heading">
			Loaded {count}
			{count === 1 ? noun.singular : (noun.plural ?? `${noun.singular}s`)}
		</h1>
		{@render toolbar?.()}
	</header>

	{@render children()}

	{#if limit !== null && count >= limit}
		<footer class="cluster">
			<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
			<a class="button" href={withLimit(limit + 50)} data-sveltekit-reset="false">Load more</a>
		</footer>
	{/if}
</SidebarLayout>

<style>
	h1 {
		font-weight: normal;
	}

	search > header {
		justify-content: space-between;
	}

	form {
		gap: var(--space-md);
	}
</style>
