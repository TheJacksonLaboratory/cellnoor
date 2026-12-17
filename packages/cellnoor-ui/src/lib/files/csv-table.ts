import type {
	ChromiumDatasetParsedFileData,
	TenxCsvValue
} from 'cellnoor-client/cellnoor-types.ts';
import { formatValue, needsDecimals } from '../format.ts';
import type { Column } from '../table/columns.ts';

export type CsvRow = Record<string, TenxCsvValue | null | undefined>;

export function csvTable(contents: ChromiumDatasetParsedFileData) {
	switch (contents.format) {
		case 'standard_csv': {
			if (contents.data.length !== 1) {
				return table(contents.columns, contents.data, false);
			}

			const [row] = contents.data;
			const fields = contents.columns.map((name) => ({ Field: name, Value: row[name] }));
			return table(['Field', 'Value'], fields, true);
		}
		case 'transposed_csv':
			return table(Object.keys(contents.data[0] ?? {}), contents.data, true);
		case 'json':
			return undefined;
	}
}

// `metricPerRow`: every row is a different metric, so numbers are formatted one by one rather than per column
function table(names: string[], rows: CsvRow[], metricPerRow: boolean) {
	const columns = names.map((name): Column<CsvRow> => {
		const values = rows.map((row) => row[name]);
		const decimals = !metricPerRow && needsDecimals(values);

		return {
			label: name,
			text: (row) => formatValue(row[name], decimals),
			numeric: values.some((v) => typeof v === 'number'),
			wrap: metricPerRow && name === 'Group Name'
		};
	});

	return { rows, columns };
}
