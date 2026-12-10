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
	import { FormFieldName } from './field-parsers.ts';

	let { data } = $props();

	const { datasets, selected, projects, projectNames, tenxAssays, orderBy, limit } = $derived(data);

	const sortFields = new Map<ChromiumDatasetField, string>([
		['delivered_at', 'Date delivered'],
		['name', 'Name']
	]);

	const SPECIMEN_LIMIT = 8;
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
			<form id="view-details" method="get" action={resolve('/(app)/chromium-datasets/details')}>
				<button class="button" disabled={!selected.size}>View details</button>
			</form>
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
				name={FormFieldName.SpecimenProjectId}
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
		<FilterGroup label="Specimen">
			<TagInput name={FormFieldName.SpecimenName} label="Name" />
			<MultiSelectFilter
				name={FormFieldName.SpecimenType}
				label="Type"
				options={options.specimenTypes}
			/>
			<MultiSelectFilter
				name={FormFieldName.SpecimenSpecies}
				label="Species"
				options={options.species}
			/>
			<MultiSelectFilter
				name={FormFieldName.SpecimenEmbeddedIn}
				label="Embedded in"
				options={options.embeddingMatrices}
			/>
			<MultiSelectFilter
				name={FormFieldName.SpecimenFixative}
				label="Fixative"
				options={options.fixatives}
			/>
			<MultiSelectFilter
				name={FormFieldName.SpecimenThermalPreservationMethod}
				label="Thermal preservation method"
				options={options.thermalPreservationMethods}
			/>
			<DateRange
				from={FormFieldName.SpecimenReceivedFrom}
				to={FormFieldName.SpecimenReceivedTo}
				label="Date received"
			/>
		</FilterGroup>
	{/snippet}

	{#if datasets.length}
		<ul class="divided">
			{#each datasets as ds (ds.id)}
				{const { id } = $derived(ds)}
				<!-- All specimens in a dataset share the same species and project -->
				{const { species, project_id } = $derived(ds.specimens[0])}
				{const project = $derived(projects.get(project_id))}
				<ListRow
					title={ds.name}
					href={resolve(`/(app)/chromium-datasets/details?ids=${id}`)}
					subtitle={project?.name}
					subtitleHref={project && resolve('/(app)/projects/[id]', { id: project_id })}
					bind:checked={
						() => selected.has(id), (checked) => (checked ? selected.add(id) : selected.delete(id))
					}
					checkbox={{ form: 'view-details', name: 'ids', value: id }}
				>
					<div class="cluster">
						{#each ds.specimens.slice(0, SPECIMEN_LIMIT) as s (`${s.id}${s.ocm_barcode_id}${s.multiplexing_tag?.tag_id}`)}
							<span>{s.name}</span>
						{/each}
						{#if ds.specimens.length > SPECIMEN_LIMIT}
							<span class="muted">+{ds.specimens.length - SPECIMEN_LIMIT} more</span>
						{/if}
					</div>
					<div class="muted">
						{formatAssayWithMultiplexing(ds.assay)} · <i>{formatLabel(species)}</i> · Delivered
						<Time datetime={ds.delivered_at} />
					</div>
				</ListRow>
			{/each}
		</ul>
	{:else}
		<p>No datasets match these filters.</p>
	{/if}
</FilteredList>
