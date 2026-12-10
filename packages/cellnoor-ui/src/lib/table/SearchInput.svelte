<script lang="ts">
	import Search from '@lucide/svelte/icons/search';

	let {
		value = $bindable(),
		label,
		shown,
		total
	}: { value: string; label: string; shown: number; total: number } = $props();
</script>

<div class="search">
	<label class="field-icon">
		<Search size="1rem" aria-hidden="true" />
		<input class="input" type="search" placeholder="Filter rows" aria-label={label} bind:value />
	</label>
	<span class="count" role="status">{value.trim() ? `${shown} of ${total}` : ''}</span>
</div>

<style>
	.search {
		display: flex;
		align-items: center;
		gap: var(--space-sm);
	}

	.field-icon {
		position: relative;
		display: flex;
		align-items: center;
		inline-size: 14rem;
		max-inline-size: 100%;

		:global(svg) {
			position: absolute;
			inset-inline-start: var(--space-sm);
			color: var(--color-muted);
			pointer-events: none;
		}
	}

	input {
		inline-size: 100%;
		padding-inline-start: 2rem;
	}
</style>
