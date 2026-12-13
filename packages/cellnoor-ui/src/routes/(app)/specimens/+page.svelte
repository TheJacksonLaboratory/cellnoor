<script lang="ts">
	import { resolve } from '$app/paths';
	import FilteredList from '#lib/FilteredList.svelte';
	import FilterGroup from '#lib/filters/FilterGroup.svelte';
	import MultiSelectFilter from '#lib/filters/MultiSelectFilter.svelte';
	import TagInput from '#lib/filters/TagInput.svelte';
	import ListRow from '#lib/ListRow.svelte';
	import Time from '#lib/Time.svelte';
	import { formatLabel } from '#lib/format.ts';
	import SelectionToolbar from '#lib/SelectionToolbar.svelte';
	import Sort from '#lib/filters/Sort.svelte';
	import PageSize from '#lib/filters/PageSize.svelte';
	import SpecimenFilters from '#lib/filters/SpecimenFilters.svelte';
	import { SpecimenFormFieldName } from '#lib/filters/specimen.ts';
	import SpecimenList from '#lib/SpecimenList.svelte';
	import ViewDetails from '#lib/ViewDetails.svelte';
	import type { SpecimenField } from 'cellnoor-client/cellnoor-types.ts';
	import { FormFieldName } from './field-parsers.ts';

	let { data } = $props();

	const { specimens, selected, projects, projectNames, orderBy, limit } = $derived(data);

	const sortFields = new Map<SpecimenField, string>([
		['received_or_created_at', 'Date received'],
		['name', 'Name'],
		['readable_id', 'ID']
	]);
</script>

<FilteredList title="Specimens" noun={{ singular: 'specimen' }} {limit} count={specimens.length}>
	{#snippet toolbar()}
		{#if specimens.length}
			<SelectionToolbar {selected} ids={specimens.map((s) => s.id)} />
			<ViewDetails {selected} action={resolve('/(app)/specimens/details')} />
		{/if}
	{/snippet}

	{#snippet filters()}
		<FilterGroup label="Results">
			<Sort fields={sortFields} {orderBy} />
			<PageSize {limit} />
		</FilterGroup>
		<SpecimenFilters>
			<TagInput name={FormFieldName.ReadableId} label="ID" />
			<MultiSelectFilter
				name={SpecimenFormFieldName.ProjectId}
				label="Project"
				options={projectNames}
			/>
		</SpecimenFilters>
	{/snippet}

	{#if specimens.length}
		<SpecimenList {specimens} {projects} {selected} />
	{:else}
		<p>No specimens match these filters.</p>
	{/if}
</FilteredList>
