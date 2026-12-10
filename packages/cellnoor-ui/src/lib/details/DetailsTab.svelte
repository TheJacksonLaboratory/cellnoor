<script lang="ts" generics="T">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import DataTable from '#lib/table/DataTable.svelte';
	import SharedFacts from '#lib/table/SharedFacts.svelte';
	import { partition, table, type Column } from '#lib/table/columns.ts';
	import type { View } from './columns.ts';
	import { hrefWith, sharedCaption } from './utils.ts';

	let {
		noun,
		rows,
		name,
		attributes,
		label,
		viewLabel,
		views = []
	}: {
		noun: string;
		rows: T[];
		name: Column<T>;
		attributes: Column<T>[];
		label: string;
		viewLabel: string;
		views?: View[];
	} = $props();

	const parts = $derived(partition(rows, attributes));

	const allViews: View[] = $derived([
		...(parts.varying.length || !views.length
			? [{ slug: 'details', label: 'Details', table: table(label, rows, [name, ...parts.varying]) }]
			: []),
		...views
	]);
	const view = $derived(
		allViews.find((v) => v.slug === page.url.searchParams.get('view')) ?? allViews[0]
	);
</script>

{#snippet toolbar(search: Snippet)}
	<div class="cluster">
		{#if allViews.length > 1}
			<nav
				class="segmented"
				aria-label={viewLabel}
				data-sveltekit-replacestate
				data-sveltekit-reset="false"
			>
				{#each allViews as v (v.slug)}
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a
						href={hrefWith(page.url, 'view', v.slug, allViews[0].slug)}
						aria-current={v.slug === view.slug ? 'page' : undefined}
					>
						{v.label}
					</a>
				{/each}
			</nav>
		{/if}
		{@render search()}
	</div>
{/snippet}

<SharedFacts caption={sharedCaption(rows.length, noun)} facts={parts.shared} />
<DataTable label={view.table.label} rows={view.table.rows} columns={view.table.columns} {toolbar} />

<style>
	.segmented {
		display: flex;
		flex-wrap: wrap;
		gap: 2px;
		padding: 3px;
		border-radius: var(--radius);
		background: var(--color-surface);

		a {
			display: flex;
			align-items: center;
			block-size: 1.875rem;
			padding-inline: var(--space-sm);
			border: 1px solid transparent;
			border-radius: var(--radius);
			color: var(--color-muted);
			text-decoration: none;

			&[aria-current] {
				border-color: var(--color-control-border);
				background: white;
				color: inherit;
				font-weight: 500;
			}
		}
	}
</style>
