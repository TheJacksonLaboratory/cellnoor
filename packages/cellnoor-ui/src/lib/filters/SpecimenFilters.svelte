<script lang="ts">
	import type { Snippet } from 'svelte';
	import FilterGroup from './FilterGroup.svelte';
	import MultiSelectFilter from './MultiSelectFilter.svelte';
	import TagInput from './TagInput.svelte';
	import TissueFilter from './TissueFilter.svelte';
	import DateRange from './DateRange.svelte';
	import * as options from './options.ts';
	import { SpecimenFormFieldName } from './specimen.ts';

	let { children }: { children?: Snippet } = $props();
</script>

<FilterGroup label="Specimen">
	{@render children?.()}
	<TagInput name={SpecimenFormFieldName.Name} label="Name" />
	<MultiSelectFilter
		name={SpecimenFormFieldName.Type}
		label="Type"
		options={options.specimenTypes}
	/>
	<MultiSelectFilter
		name={SpecimenFormFieldName.Species}
		label="Species"
		options={options.species}
	/>
	<MultiSelectFilter
		name={SpecimenFormFieldName.EmbeddedIn}
		label="Embedded in"
		options={options.embeddingMatrices}
	/>
	<MultiSelectFilter
		name={SpecimenFormFieldName.Fixative}
		label="Fixative"
		options={options.fixatives}
	/>
	<MultiSelectFilter
		name={SpecimenFormFieldName.ThermalPreservationMethod}
		label="Thermal preservation method"
		options={options.thermalPreservationMethods}
	/>
	<TissueFilter />
	<DateRange
		from={SpecimenFormFieldName.ReceivedFrom}
		to={SpecimenFormFieldName.ReceivedTo}
		label="Date received"
	/>
</FilterGroup>
