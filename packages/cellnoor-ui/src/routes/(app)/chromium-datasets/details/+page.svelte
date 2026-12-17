<script lang="ts">
	import { page } from '$app/state';
	import FileBrowser from '#lib/files/FileBrowser.svelte';
	import { leaves } from '#lib/files/file-tree.ts';
	import DataTable from '#lib/table/DataTable.svelte';
	import SharedFacts from '#lib/table/SharedFacts.svelte';
	import { partition } from '#lib/table/columns.ts';
	import DetailsPage from '#lib/details/DetailsPage.svelte';
	import DetailsTab from '#lib/details/DetailsTab.svelte';
	import {
		libraryAttributes,
		libraryName,
		specimenAttributes,
		specimenName,
		uniqueSpecimens
	} from '#lib/details/columns.ts';
	import { hrefWith, sharedCaption } from '#lib/details/utils.ts';
	import {
		datasetAttributes,
		datasetName,
		libraryMetricViews,
		specimenCount,
		specimenMetricViews,
		uniqueLibraries
	} from './columns.ts';

	let { data } = $props();

	const { datasets, projects, people } = $derived(data);

	const title = $derived(datasets.length > 1 ? `${datasets.length} datasets` : datasets[0].name);

	const datasetParts = $derived(partition(datasets, datasetAttributes));
	const specimens = $derived(uniqueSpecimens(datasets));
	const libraries = $derived(uniqueLibraries(datasets));

	const tabs = $derived([
		{ value: 'datasets', label: 'Datasets', count: datasets.length },
		{ value: 'specimens', label: 'Specimens', count: specimens.length },
		{ value: 'libraries', label: 'Libraries', count: libraries.length },
		{ value: 'files', label: 'Files', count: datasets.flatMap((d) => leaves(d.files)).length }
	]);
</script>

<DetailsPage {title} label="Dataset contents" {tabs}>
	{#snippet children(tab)}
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
			<DetailsTab
				noun="specimens"
				label="Specimen details"
				viewLabel="Specimen view"
				rows={specimens}
				name={specimenName}
				attributes={specimenAttributes(projects, people)}
				views={specimenMetricViews(datasets)}
			/>
		{:else if tab === 'libraries'}
			<DetailsTab
				noun="libraries"
				label="Libraries"
				viewLabel="Library view"
				rows={libraries}
				name={libraryName}
				attributes={libraryAttributes}
				views={libraryMetricViews(datasets)}
			/>
		{:else}
			<FileBrowser
				{datasets}
				selected={page.url.searchParams.get('file')}
				href={(datasetId, path) => hrefWith(page.url, 'file', `${datasetId}/${path}`)}
			/>
		{/if}
	{/snippet}
</DetailsPage>
