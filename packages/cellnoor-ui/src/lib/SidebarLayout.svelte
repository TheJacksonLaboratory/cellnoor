<script lang="ts">
	import type { Snippet } from 'svelte';

	let { sidebar, children }: { sidebar: Snippet; children: Snippet } = $props();
</script>

<div class="sidebar-layout">
	<aside class="stack">
		{@render sidebar()}
	</aside>

	<section class="stack">
		{@render children()}
	</section>
</div>

<style>
	.sidebar-layout {
		display: grid;
		grid-template-columns: minmax(min-content, 20rem) minmax(0, 1fr);
		gap: var(--space-xl);
		align-items: start;
	}

	aside {
		position: sticky;
		inset-block-start: calc(var(--nav-block-size) + var(--space-md));
		max-block-size: calc(100dvh - var(--nav-block-size) - 2 * var(--space-md));
		overflow-y: auto;
		overscroll-behavior: contain;
		/* A scroll box clips anything drawn outside it: this leaves room for focus rings and the scrollbar without moving the content */
		margin: calc(-1 * var(--space-xs)) calc(-1 * var(--space-md)) calc(-1 * var(--space-xs))
			calc(-1 * var(--space-xs));
		padding: var(--space-xs) var(--space-md) var(--space-xs) var(--space-xs);
	}
</style>
