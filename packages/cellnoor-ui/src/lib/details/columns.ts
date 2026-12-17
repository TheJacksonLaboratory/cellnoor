import { resolve } from '$app/paths';
import type { TaggedSpecimen } from 'cellnoor-client/cellnoor-types.ts';
import type { LibraryDetailed } from './library.ts';
import {
	formatDate,
	formatEmbeddingMatrix,
	formatFixative,
	formatLabel,
	formatNumber,
	formatValue,
	needsDecimals
} from '#lib/format.ts';
import { table, type Column, type Table } from '#lib/table/columns.ts';

type Named = { name: string };

export type View = { slug: string; label: string; table: Table };

export function uniqueBy<T>(items: T[], key: (item: T) => string) {
	return [...new Map(items.map((item) => [key(item), item])).values()];
}

export const specimenHref = (id: string) => resolve(`/(app)/specimens/details?ids=${id}`);

export const specimenName: Column<TaggedSpecimen> = {
	label: 'Specimen',
	text: (s) => s.name,
	href: (s) => specimenHref(s.id)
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

export function uniqueSpecimens(parents: { specimens: TaggedSpecimen[] }[]) {
	return uniqueBy(
		parents.flatMap((p) => p.specimens),
		(s) => `${s.id}/${s.multiplexing_tag?.tag_id}/${s.ocm_barcode_id}`
	);
}

type Library = Pick<
	LibraryDetailed,
	| 'id'
	| 'readable_id'
	| 'prepared_at'
	| 'single_index_set_name'
	| 'dual_index_set_name'
	| 'number_of_sample_index_pcr_cycles'
	| 'target_reads_per_cell'
>;

export const libraryHref = (id: string) => resolve(`/(app)/libraries/details?ids=${id}`);

export const libraryName: Column<Library> = {
	label: 'Library',
	text: (l) => l.readable_id,
	href: (l) => libraryHref(l.id)
};

export const libraryAttributes: Column<Library>[] = [
	{ group: 'Metadata', label: 'Prepared', text: (l) => formatDate(l.prepared_at) },
	{
		group: 'Library',
		label: 'Index set',
		text: (l) => l.single_index_set_name ?? l.dual_index_set_name
	},
	{
		group: 'Library',
		label: 'Sample index PCR cycles',
		text: (l) => formatValue(l.number_of_sample_index_pcr_cycles),
		numeric: true
	},
	{
		group: 'Library',
		label: 'Target reads per cell',
		text: (l) => formatValue(l.target_reads_per_cell),
		numeric: true
	}
];

export const libraryType: Column<LibraryDetailed> = {
	group: 'Library',
	label: 'Type',
	text: (l) => l.type
};

// All specimens in a library belong to one project (the API's libraries query relies on this too)
export const libraryProject = (projects: Map<string, Named>): Column<LibraryDetailed> => ({
	group: 'Metadata',
	label: 'Project',
	text: (l) => l.specimens[0] && projects.get(l.specimens[0].project_id)?.name
});

export const preparedBy = (people: Map<string, Named>): Column<LibraryDetailed> => ({
	group: 'Metadata',
	label: 'Prepared by',
	text: (l) =>
		l.preparers
			.flatMap((id) => people.get(id)?.name ?? [])
			.toSorted()
			.join(', ')
});

type Measurement = LibraryDetailed['measurements'][number];
type Data = Measurement['data'];
type Method = Data['type'];
type DataOf<M extends Method> = Extract<Data, { type: M }>;

type MeasurementRow<D extends Data = Data> = {
	library: LibraryDetailed;
	measurement: Measurement;
	data: D;
};

export function measurementViews(libraries: LibraryDetailed[], people: Map<string, Named>): View[] {
	const common: Column<MeasurementRow>[] = [
		{
			label: 'Library',
			text: (r) => r.library.readable_id,
			href: (r) => libraryHref(r.library.id)
		},
		{ label: 'Measured', text: (r) => formatDate(r.measurement.measured_at) },
		{ label: 'Measured by', text: (r) => people.get(r.measurement.measured_by)?.name },
		{ label: 'Instrument', text: (r) => r.data.instrument_name }
	];

	function concentration(rows: MeasurementRow[], unit: string): Column<MeasurementRow> {
		const decimals = needsDecimals(rows.map((r) => r.data.concentration.value));

		return {
			label: `Concentration (${unit})`,
			text: (r) => formatNumber(r.data.concentration.value, decimals),
			numeric: true
		};
	}

	const columns: {
		[M in Method]: (rows: MeasurementRow<DataOf<M>>[]) => Column<MeasurementRow<DataOf<M>>>[];
	} = {
		electrophoretic: (rows) => [
			...common,
			concentration(rows, 'pg/µl'),
			{ label: 'Mean size (bp)', text: (r) => formatValue(r.data.mean_size_bp), numeric: true },
			{ label: 'Sizing range (bp)', text: (r) => r.data.sizing_range.join('–') }
		],
		fluorometric: (rows) => [...common, concentration(rows, 'ng/µl')]
	};

	const rows: MeasurementRow[] = libraries.flatMap((library) =>
		library.measurements.map((measurement) => ({ library, measurement, data: measurement.data }))
	);

	function view<M extends Method>(method: M): View[] {
		const methodRows = rows.filter((r): r is MeasurementRow<DataOf<M>> => r.data.type === method);

		if (!methodRows.length) {
			return [];
		}

		const label = `${formatLabel(method)} measurements`;

		return [
			{
				slug: method,
				label,
				table: table(label, methodRows, columns[method](methodRows))
			}
		];
	}

	return (Object.keys(columns) as Method[]).flatMap(view);
}
