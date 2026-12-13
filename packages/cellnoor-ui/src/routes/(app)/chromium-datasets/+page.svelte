<script lang="ts">
	import { resolve } from '$app/paths';
	import FilteredList from '#lib/FilteredList.svelte';
	import FilterGroup from '#lib/filters/FilterGroup.svelte';
	import MultiSelectFilter from '#lib/filters/MultiSelectFilter.svelte';
	import TagInput from '#lib/filters/TagInput.svelte';
	import DateRange from '#lib/filters/DateRange.svelte';
	import * as options from '#lib/filters/options.ts';
	import ListRow from '#lib/ListRow.svelte';
	import Time from '#lib/Time.svelte';
	import { formatAssayWithMultiplexing, formatLabel } from '#lib/format.ts';
	import SelectionToolbar from '#lib/SelectionToolbar.svelte';
	import Sort from '#lib/filters/Sort.svelte';
	import PageSize from '#lib/filters/PageSize.svelte';
	import type { ChromiumDatasetField } from 'cellnoor-client/cellnoor-types.ts';
	import SpecimenFilters from '#lib/filters/SpecimenFilters.svelte';
	import { SpecimenFormFieldName } from '#lib/filters/specimen.ts';
	import ChromiumDatasetList from '#lib/ChromiumDatasetList.svelte';
	import ViewDetails from '#lib/ViewDetails.svelte';
	import { FormFieldName } from './field-parsers.ts';

	let { data } = $props();

	const { datasets, selected, projects, projectNames, tenxAssays, orderBy, limit } = $derived(data);

	const sortFields = new Map<ChromiumDatasetField, string>([
		['delivered_at', 'Date delivered'],
		['name', 'Name']
	]);
</script>

<FilteredList
	title="Chromium datasets"
	noun={{ singular: 'Chromium dataset' }}
	{limit}
	count={datasets.length}
>
	{#snippet toolbar()}
		{#if datasets.length}
			<SelectionToolbar {selected} ids={datasets.map((ds) => ds.id)} />
			<ViewDetails {selected} action={resolve('/(app)/chromium-datasets/details')} />
		{/if}
	{/snippet}

	{#snippet filters()}
		<FilterGroup label="Results">
			<Sort fields={sortFields} {orderBy} />
			<PageSize {limit} />
		</FilterGroup>
		<FilterGroup label="Dataset">
			<TagInput name={FormFieldName.Name} label="Name" />
			<MultiSelectFilter
				name={SpecimenFormFieldName.ProjectId}
				label="Project"
				options={projectNames}
			/>
			<DateRange
				from={FormFieldName.DeliveredFrom}
				to={FormFieldName.DeliveredTo}
				label="Date delivered"
			/>
		</FilterGroup>
		<FilterGroup label="Assay">
			<MultiSelectFilter name={FormFieldName.AssayName} label="Name" options={tenxAssays} />
			<MultiSelectFilter
				name={FormFieldName.AssayMultiplexingType}
				label="Multiplexing type"
				options={options.multiplexingTypes}
			/>
			<MultiSelectFilter
				name={FormFieldName.AssayLibraryType}
				label="Library type"
				options={options.libraryTypes}
			/>
		</FilterGroup>
		<SpecimenFilters />
	{/snippet}

	{#if datasets.length}
		<ChromiumDatasetList {datasets} {projects} {selected} />
	{:else}
		<p>No datasets match these filters.</p>
	{/if}
</FilteredList>
