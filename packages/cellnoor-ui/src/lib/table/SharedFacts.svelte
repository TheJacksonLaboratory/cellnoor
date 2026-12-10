<script lang="ts">
	import type { Fact } from './columns.ts';

	let { caption, facts }: { caption?: string; facts: Fact[] } = $props();

	const groups = $derived(Map.groupBy(facts, (fact) => fact.group ?? ''));
</script>

{#if facts.length}
	<section class="panel">
		{#if caption}
			<h2 class="panel-header">{caption}</h2>
		{/if}
		<div class="groups panel-body">
			{#each groups as [group, groupFacts] (group)}
				<section class="group">
					{#if group}
						<svelte:element this={caption ? 'h3' : 'h2'} class="heading">{group}</svelte:element>
					{/if}
					<dl>
						{#each groupFacts as { label, value, italic } (label)}
							<dt class="muted">{label}</dt>
							<dd>
								{#if italic}<i>{value}</i>{:else}{value}{/if}
							</dd>
						{/each}
					</dl>
				</section>
			{/each}
		</div>
	</section>
{/if}

<style>
	.groups {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-lg) calc(2 * var(--space-2xl));
	}

	.group {
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
	}

	dl {
		display: grid;
		grid-template-columns: max-content minmax(0, 1fr);
		gap: var(--space-md);
		align-items: baseline;
		margin: 0;
	}

	dd {
		margin: 0;
		overflow-wrap: anywhere;
	}
</style>
