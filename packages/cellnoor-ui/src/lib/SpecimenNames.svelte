<script lang="ts">
	let { names }: { names: string[] } = $props();

	const LIMIT = 8;
</script>

<div class="cluster">
	{#each names.slice(0, LIMIT) as name (name)}
		<span>{name}</span>
	{/each}
	{#if names.length > LIMIT}
		<span class="muted">+{names.length - LIMIT} more</span>
	{/if}
</div>
