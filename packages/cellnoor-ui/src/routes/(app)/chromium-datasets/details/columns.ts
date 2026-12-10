import { resolve } from '$app/paths';
import {
	libraryTypeValues,
	type ChromiumDatasetDetailed,
	type KeySpecimenMetrics
} from 'cellnoor-client/cellnoor-types.ts';
import {
	formatDate,
	formatNumber,
	formatSampleMultiplexing,
	formatValue,
	needsDecimals
} from '#lib/format.ts';
import { table, type Column } from '#lib/table/columns.ts';
import { uniqueBy, type View } from '#lib/details/columns.ts';

type Dataset = ChromiumDatasetDetailed;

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

export function uniqueLibraries(datasets: Dataset[]) {
	return uniqueBy(
		datasets.flatMap((d) => d.libraries),
		(l) => l.id
	);
}

type MetricRow = KeySpecimenMetrics & { dataset: string };

export function metricViews(datasets: Dataset[]): View[] {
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
				table: table(`${libraryType} metrics`, rows, columns)
			}
		];
	});
}
