<script lang="ts">
	import type { SvelteSet } from 'svelte/reactivity';
	import type { ResolvedPathname } from '$app/types';

	let { selected, action }: { selected: SvelteSet<string>; action: ResolvedPathname } = $props();
</script>

<form method="get" {action}>
	{#each selected as id (id)}
		<input type="hidden" name="ids" value={id} />
	{/each}
	<button class="button" disabled={!selected.size}>View details</button>
</form>

<style>
	.button:not(:disabled) {
		border-color: var(--color-accent);
		background: var(--color-accent);
		color: white;

		&:hover {
			background: color-mix(in oklab, var(--color-accent) 85%, black);
		}
	}
</style>
