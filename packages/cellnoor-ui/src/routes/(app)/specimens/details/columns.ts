import type { SpecimenDetailed } from 'cellnoor-client/cellnoor-types.ts';
import { formatDate, formatNumber, needsDecimals } from '#lib/format.ts';
import { table, type Column } from '#lib/table/columns.ts';
import { specimenHref, type View } from '#lib/details/columns.ts';

type MeasurementRow = {
	specimen: SpecimenDetailed;
	measurement: SpecimenDetailed['measurements'][number];
};

export function measurementViews(
	specimens: SpecimenDetailed[],
	people: Map<string, { name: string }>
): View[] {
	const rows: MeasurementRow[] = specimens.flatMap((specimen) =>
		specimen.measurements.map((measurement) => ({ specimen, measurement }))
	);

	const quantities = [...new Set(rows.map((r) => r.measurement.data.quantity))].toSorted();

	return quantities.map((quantity) => {
		const quantityRows = rows.filter((r) => r.measurement.data.quantity === quantity);
		const decimals = needsDecimals(quantityRows.map((r) => r.measurement.data.value));
		const label = `${quantity} measurements`;

		const columns: Column<MeasurementRow>[] = [
			{
				label: 'Specimen',
				text: (r) => r.specimen.name,
				href: (r) => specimenHref(r.specimen.id)
			},
			{ label: 'Measured', text: (r) => formatDate(r.measurement.measured_at) },
			{ label: 'Measured by', text: (r) => people.get(r.measurement.measured_by)?.name },
			{ label: 'Instrument', text: (r) => r.measurement.data.instrument_name },
			{
				label: quantity,
				text: (r) => formatNumber(r.measurement.data.value, decimals),
				numeric: true
			}
		];

		return { slug: quantity.toLowerCase(), label, table: table(label, quantityRows, columns) };
	});
}
