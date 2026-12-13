<script lang="ts">
	import DetailsPage from '#lib/details/DetailsPage.svelte';
	import DetailsTab from '#lib/details/DetailsTab.svelte';
	import { specimenAttributes, specimenName } from '#lib/details/columns.ts';
	import { measurementViews } from './columns.ts';

	let { data } = $props();

	const { specimens, projects, people } = $derived(data);

	const title = $derived(
		specimens.length > 1 ? `${specimens.length} specimens` : specimens[0].name
	);

	const tabs = $derived([{ value: 'specimens', label: 'Specimens', count: specimens.length }]);
</script>

<DetailsPage {title} label="Specimen contents" {tabs}>
	<!-- There is only one tab, so this doesn't use a `children(tab)` snippet. Add the snippet back when adding a second tab. -->
	<DetailsTab
		noun="specimens"
		label="Specimen details"
		viewLabel="Specimen view"
		rows={specimens}
		name={specimenName}
		attributes={specimenAttributes(projects, people)}
		views={measurementViews(specimens, people)}
	/>
</DetailsPage>
