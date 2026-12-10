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
	import { formatLabel } from '#lib/format.ts';
	import SelectionToolbar from '#lib/SelectionToolbar.svelte';
	import Sort from '#lib/filters/Sort.svelte';
	import PageSize from '#lib/filters/PageSize.svelte';
	import SpecimenFilters from '#lib/filters/SpecimenFilters.svelte';
	import { SpecimenFormFieldName } from '#lib/filters/specimen.ts';
	import SpecimenNames from '#lib/SpecimenNames.svelte';
	import type { LibraryField } from 'cellnoor-client/cellnoor-types.ts';
	import { FormFieldName } from './field-parsers.ts';

	let { data } = $props();

	const { libraries, selected, projects, projectNames, orderBy, limit } = $derived(data);

	const sortFields = new Map<LibraryField, string>([
		['prepared_at', 'Date prepared'],
		['readable_id', 'ID']
	]);
</script>

<FilteredList
	title="Libraries"
	noun={{ singular: 'library', plural: 'libraries' }}
	{limit}
	count={libraries.length}
>
	{#snippet toolbar()}
		{#if libraries.length}
			<SelectionToolbar {selected} ids={libraries.map((lib) => lib.id)} />
			<form id="view-details" method="get" action={resolve('/(app)/libraries/details')}>
				<button class="button" disabled={!selected.size}>View details</button>
			</form>
		{/if}
	{/snippet}

	{#snippet filters()}
		<FilterGroup label="Results">
			<Sort fields={sortFields} {orderBy} />
			<PageSize {limit} />
		</FilterGroup>
		<FilterGroup label="Library">
			<TagInput name={FormFieldName.ReadableId} label="ID" />
			<MultiSelectFilter
				name={SpecimenFormFieldName.ProjectId}
				label="Project"
				options={projectNames}
			/>
			<MultiSelectFilter name={FormFieldName.Type} label="Type" options={options.libraryTypes} />
			<DateRange
				from={FormFieldName.PreparedFrom}
				to={FormFieldName.PreparedTo}
				label="Date prepared"
			/>
		</FilterGroup>
		<SpecimenFilters />
	{/snippet}

	{#if libraries.length}
		<ul class="divided">
			{#each libraries as lib (lib.id)}
				{const { id, species, project_id } = $derived(lib)}
				{const project = $derived(projects.get(project_id))}
				<ListRow
					title={lib.readable_id}
					href={resolve(`/(app)/libraries/details?ids=${id}`)}
					subtitle={project?.name}
					subtitleHref={project && resolve('/(app)/projects/[id]', { id: project_id })}
					bind:checked={
						() => selected.has(id), (checked) => (checked ? selected.add(id) : selected.delete(id))
					}
					checkbox={{ form: 'view-details', name: 'ids', value: id }}
				>
					<SpecimenNames names={lib.specimen_names} />
					<div class="muted">
						{lib.type} · <i>{formatLabel(species)}</i> · Prepared
						<Time datetime={lib.prepared_at} />
					</div>
				</ListRow>
			{/each}
		</ul>
	{:else}
		<p>No libraries match these filters.</p>
	{/if}
</FilteredList>
