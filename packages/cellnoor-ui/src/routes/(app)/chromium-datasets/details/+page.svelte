<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import FileBrowser from '#lib/files/FileBrowser.svelte';
	import { leaves } from '#lib/files/file-tree.ts';
	import DataTable from '#lib/table/DataTable.svelte';
	import SharedFacts from '#lib/table/SharedFacts.svelte';
	import { partition, type Column } from '#lib/table/columns.ts';
	import {
		datasetAttributes,
		datasetName,
		libraryAttributes,
		libraryName,
		metricViews,
		specimenAttributes,
		specimenCount,
		specimenName,
		uniqueLibraries,
		uniqueSpecimens
	} from './columns.ts';

	let { data } = $props();

	const { datasets, projects, people } = $derived(data);

	const title = $derived(datasets.length > 1 ? `${datasets.length} datasets` : datasets[0].name);

	const sharedCaption = (n: number, noun: string) =>
		n > 1 ? `Shared among all ${n} ${noun}` : undefined;

	function hrefWith(name: string, value: string, defaultValue?: string) {
		const url = new URL(page.url.href);

		if (value === defaultValue) {
			url.searchParams.delete(name);
		} else {
			url.searchParams.set(name, value);
		}

		return url.search;
	}

	const datasetParts = $derived(partition(datasets, datasetAttributes));

	const specimens = $derived(uniqueSpecimens(datasets));
	const specimenParts = $derived(partition(specimens, specimenAttributes(projects, people)));
	const metrics = $derived(metricViews(datasets));
	const views = $derived([
		...(specimenParts.varying.length || !metrics.length
			? [{ slug: 'details', label: 'Details' }]
			: []),
		...metrics.map(({ slug, label }) => ({ slug, label }))
	]);
	const view = $derived(
		views.find((v) => v.slug === page.url.searchParams.get('view')) ?? views[0]
	);

	type ErasedTable = { label: string; rows: unknown[]; columns: Column<unknown>[] };

	const erase = <T,>(label: string, rows: T[], columns: Column<T>[]) =>
		({ label, rows, columns }) as unknown as ErasedTable;

	const specimenTable = $derived.by(() => {
		const metricView = metrics.find((m) => m.slug === view.slug);

		return metricView
			? erase(`${metricView.label} metrics`, metricView.rows, metricView.columns)
			: erase('Specimen details', specimens, [specimenName, ...specimenParts.varying]);
	});

	const libraries = $derived(uniqueLibraries(datasets));
	const libraryParts = $derived(partition(libraries, libraryAttributes));

	const tabs = $derived([
		{ value: 'datasets', label: 'Datasets', count: datasets.length },
		{ value: 'specimens', label: 'Specimens', count: specimens.length },
		{ value: 'libraries', label: 'Libraries', count: libraries.length },
		{ value: 'files', label: 'Files', count: datasets.flatMap((d) => leaves(d.files)).length }
	]);
	const tab = $derived(
		(tabs.find((t) => t.value === page.url.searchParams.get('tab')) ?? tabs[0]).value
	);
</script>

<svelte:head>
	<title>{title} · cellnoor</title>
</svelte:head>

{#snippet specimenToolbar(search: Snippet)}
	<div class="cluster">
		{#if views.length > 1}
			<nav
				class="segmented"
				aria-label="Specimen view"
				data-sveltekit-replacestate
				data-sveltekit-reset="false"
			>
				{#each views as v (v.slug)}
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a
						href={hrefWith('view', v.slug, views[0].slug)}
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

<div class="details">
	<h1 class="title">{title}</h1>

	<div class="stack">
		<nav
			class="tab-list"
			aria-label="Dataset contents"
			data-sveltekit-replacestate
			data-sveltekit-reset="false"
		>
			{#each tabs as t (t.value)}
				<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
				<a
					class="tab"
					href={hrefWith('tab', t.value, tabs[0].value)}
					aria-current={t.value === tab ? 'page' : undefined}
				>
					{t.label}
					<span class="count">{t.count}</span>
				</a>
			{/each}
		</nav>

		{#if tab === 'datasets'}
			<SharedFacts
				caption={sharedCaption(datasets.length, 'datasets')}
				facts={datasetParts.shared}
			/>
			{#if datasets.length > 1}
				<DataTable
					label="Datasets"
					rows={datasets}
					columns={[datasetName, ...datasetParts.varying, specimenCount]}
				/>
			{/if}
		{:else if tab === 'specimens'}
			<SharedFacts
				caption={sharedCaption(specimens.length, 'specimens')}
				facts={specimenParts.shared}
			/>
			<DataTable
				label={specimenTable.label}
				rows={specimenTable.rows}
				columns={specimenTable.columns}
				toolbar={specimenToolbar}
			/>
		{:else if tab === 'libraries'}
			<SharedFacts
				caption={sharedCaption(libraries.length, 'libraries')}
				facts={libraryParts.shared}
			/>
			<DataTable
				label="Libraries"
				rows={libraries}
				columns={[libraryName, ...libraryParts.varying]}
			/>
		{:else}
			<FileBrowser
				{datasets}
				selected={page.url.searchParams.get('file')}
				href={(datasetId, path) => hrefWith('file', `${datasetId}/${path}`)}
			/>
		{/if}
	</div>
</div>

<style>
	.details {
		display: flex;
		flex-direction: column;
		gap: var(--space-xl);
	}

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
