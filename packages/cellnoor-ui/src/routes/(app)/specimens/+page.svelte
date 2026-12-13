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
	import { specimenHref } from '#lib/details/columns.ts';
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
			<form id="view-details" method="get" action={resolve('/(app)/specimens/details')}>
				<button class="button" disabled={!selected.size}>View details</button>
			</form>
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
		<ul class="divided">
			{#each specimens as specimen (specimen.id)}
				{const { id, project_id } = $derived(specimen)}
				{const project = $derived(projects.get(project_id))}
				<ListRow
					title={specimen.name}
					href={specimenHref(id)}
					subtitle={project?.name}
					subtitleHref={project && resolve('/(app)/projects/[id]', { id: project_id })}
					bind:checked={
						() => selected.has(id), (checked) => (checked ? selected.add(id) : selected.delete(id))
					}
					checkbox={{ form: 'view-details', name: 'ids', value: id }}
				>
					<div class="muted">
						{specimen.readable_id} · {formatLabel(specimen.type_)} ·
						<i>{formatLabel(specimen.species)}</i> · {specimen.tissue} · Received
						<Time datetime={specimen.received_or_created_at} />
					</div>
				</ListRow>
			{/each}
		</ul>
	{:else}
		<p>No specimens match these filters.</p>
	{/if}
</FilteredList>
