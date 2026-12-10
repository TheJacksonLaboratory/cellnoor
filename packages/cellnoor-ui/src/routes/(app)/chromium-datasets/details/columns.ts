import { resolve } from '$app/paths';
import {
	libraryTypeValues,
	type ChromiumDatasetDetailed,
	type KeySpecimenMetrics,
	type LibraryCompact,
	type TaggedSpecimen
} from 'cellnoor-client/cellnoor-types.ts';
import {
	formatDate,
	formatEmbeddingMatrix,
	formatFixative,
	formatLabel,
	formatNumber,
	formatSampleMultiplexing,
	formatValue,
	needsDecimals
} from '#lib/format.ts';
import type { Column } from '#lib/table/columns.ts';

type Dataset = ChromiumDatasetDetailed;
type Named = { name: string };

export const datasetName: Column<Dataset> = {
	label: 'Dataset',
	text: (d) => d.name,
	href: (d) => resolve(`/(app)/chromium-datasets/details?ids=${d.id}`)
};

export const datasetAttributes: Column<Dataset>[] = [
	{
		group: 'Assay',
		label: 'Assay',
		shortLabel: 'Name',
		text: (d) => `${d.assay.name} (${d.assay.chemistry_version})`,
		wrap: true
	},
	{
		group: 'Assay',
		label: 'Multiplexing',
		text: (d) =>
			d.assay.sample_multiplexing && formatSampleMultiplexing(d.assay.sample_multiplexing)
	},
	{
		group: 'Analysis',
		label: 'Pipeline',
		text: (d) => `${d.pipeline_name} ${d.pipeline_command} ${d.pipeline_version}`,
		wrap: true
	},
	{
		group: 'Analysis',
		label: 'Reference',
		text: (d) => d.reference_packages.map((r) => r.name).join(', '),
		wrap: true
	},
	{
		group: 'Analysis',
		label: 'Probe set',
		text: (d) => [d.predesigned_probe_set_name, d.custom_probe_set_name].filter(Boolean).join(', '),
		wrap: true
	},
	{
		group: 'Chromium Run',
		label: 'Chromium run date',
		shortLabel: 'Date',
		text: (d) => formatDate(d.chromium_run.run_at)
	},
	{
		group: 'Chromium Run',
		label: 'iLab request',
		text: (d) => iLabRequestIds(d).join(', '),
		wrap: true
	},
	{ group: 'Other', label: 'Delivered', text: (d) => formatDate(d.delivered_at) }
];

export const specimenCount: Column<Dataset> = {
	label: 'Specimens',
	text: (d) => formatNumber(d.specimens.length, false),
	numeric: true
};

function iLabRequestIds({ chromium_run: { additional_data } }: Dataset) {
	const ids =
		additional_data && typeof additional_data === 'object' && 'ilab_request_ids' in additional_data
			? additional_data.ilab_request_ids
			: null;

	return Array.isArray(ids) ? ids.filter((id) => typeof id === 'string') : [];
}

export const specimenName: Column<TaggedSpecimen> = {
	label: 'Specimen',
	text: (s) => s.name,
	href: (s) => resolve('/(app)/specimens/[id]', { id: s.id })
};

export function specimenAttributes(
	projects: Map<string, Named>,
	people: Map<string, Named>
): Column<TaggedSpecimen>[] {
	const metadata = 'Metadata';
	const sample = 'Sample';

	return [
		{ group: metadata, label: 'Project', text: (s) => projects.get(s.project_id)?.name },
		{
			group: metadata,
			label: 'Submitted by',
			text: (s) => s.submitted_by && people.get(s.submitted_by)?.name
		},
		{ group: metadata, label: 'Received', text: (s) => formatDate(s.received_or_created_at) },
		{ group: metadata, label: 'Given to', text: (s) => givenTo(s, people) },
		{ group: sample, label: 'ID', text: (s) => s.readable_id },
		{ group: sample, label: 'Species', text: (s) => formatLabel(s.species), italic: true },
		{
			group: sample,
			label: 'Host species',
			text: (s) => s.host_species && formatLabel(s.host_species),
			italic: true
		},
		{ group: sample, label: 'Tissue', text: (s) => s.tissue },
		{ group: sample, label: 'Type', text: (s) => formatLabel(s.type_) },
		{ group: sample, label: 'Fixative', text: (s) => s.fixative && formatFixative(s.fixative) },
		{
			group: sample,
			label: 'Embedded in',
			text: (s) => s.embedded_in && formatEmbeddingMatrix(s.embedded_in)
		},
		{
			group: sample,
			label: 'Preservation',
			text: (s) => s.thermal_preservation_method && formatLabel(s.thermal_preservation_method)
		},
		{ group: sample, label: 'Multiplexing tag', text: (s) => s.multiplexing_tag?.tag_id },
		{ group: sample, label: 'OCM barcode', text: (s) => s.ocm_barcode_id }
	];
}

function givenTo({ given_to, given_at }: TaggedSpecimen, people: Map<string, Named>) {
	const name = given_to && people.get(given_to)?.name;

	if (!name) {
		return null;
	}

	return given_at ? `${name} on ${formatDate(given_at)}` : name;
}

export function uniqueSpecimens(datasets: Dataset[]) {
	return uniqueBy(
		datasets.flatMap((d) => d.specimens),
		(s) => `${s.id}/${s.multiplexing_tag?.tag_id}/${s.ocm_barcode_id}`
	);
}

export const libraryName: Column<Omit<LibraryCompact, 'type' | 'links'>> = {
	label: 'Library',
	text: (l) => l.readable_id
};

export const libraryAttributes: Column<Omit<LibraryCompact, 'type' | 'links'>>[] = [
	{
		label: 'Target reads per cell',
		text: (l) => formatValue(l.target_reads_per_cell),
		numeric: true
	},
	{ label: 'Prepared', text: (l) => formatDate(l.prepared_at) }
];

export function uniqueLibraries(datasets: Dataset[]) {
	return uniqueBy(
		datasets.flatMap((d) => d.libraries),
		(l) => l.id
	);
}

function uniqueBy<T>(items: T[], key: (item: T) => string) {
	return [...new Map(items.map((item) => [key(item), item])).values()];
}

type MetricRow = KeySpecimenMetrics & { dataset: string };

export function metricViews(datasets: Dataset[]) {
	return libraryTypeValues.flatMap((libraryType) => {
		const rows: MetricRow[] = datasets.flatMap((d) =>
			(d.key_metrics[libraryType] ?? []).map((m) => ({ ...m, dataset: d.name }))
		);

		if (!rows.length) {
			return [];
		}

		const metricNames = new Set(rows.flatMap((r) => Object.keys(r.renamed_metrics)));
		const namesRepeat = new Set(rows.map((r) => r.specimen_name)).size < rows.length;

		const columns: Column<MetricRow>[] = [
			{
				label: 'Specimen',
				text: (r) => r.specimen_name,
				href: (r) => resolve('/(app)/specimens/[id]', { id: r.specimen_id })
			},
			...(namesRepeat ? [{ label: 'Dataset', text: (r: MetricRow) => r.dataset }] : []),
			...[...metricNames].map((name): Column<MetricRow> => {
				const decimals = needsDecimals(rows.map((r) => r.renamed_metrics[name]));

				return {
					label: name,
					text: (r) => formatValue(r.renamed_metrics[name], decimals),
					numeric: true
				};
			})
		];

		return [
			{
				slug: libraryType.toLowerCase().replaceAll(' ', '-'),
				label: libraryType,
				rows,
				columns
			}
		];
	});
}
