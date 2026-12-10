import { describe, expect, test } from 'bun:test';
import type { TransposedCsvRow } from 'cellnoor-client/cellnoor-types.ts';
import { csvTable } from './csv-table.ts';

const texts = (table: ReturnType<typeof csvTable>) =>
	table?.rows.map((row) => table.columns.map((column) => column.text(row)));

describe('csvTable', () => {
	test('gives a column two decimals when any of its numbers needs them', () => {
		const table = csvTable({
			format: 'standard_csv',
			columns: ['Sample', 'Cells', 'Ratio'],
			data: [
				{ Sample: 'a', Cells: 1000, Ratio: 1 },
				{ Sample: 'b', Cells: 2000, Ratio: 0.5 }
			]
		});

		expect(texts(table)).toEqual([
			['a', '1,000', '1.00'],
			['b', '2,000', '0.50']
		]);
		expect(table?.columns.map((c) => c.numeric)).toEqual([false, true, true]);
	});

	test('shows a one-row CSV as field and value rows, each number formatted alone', () => {
		const table = csvTable({
			format: 'standard_csv',
			columns: ['Cells', 'Ratio'],
			data: [{ Cells: 1000, Ratio: 0.5 }]
		});

		expect(table?.columns.map((c) => c.label)).toEqual(['Field', 'Value']);
		expect(texts(table)).toEqual([
			['Cells', '1,000'],
			['Ratio', '0.50']
		]);
	});

	test('takes transposed columns from the first row and wraps the group name', () => {
		const row = {
			Category: 'Cells',
			'Group Name': 'sample',
			'Grouped By': 'Physical library ID',
			'Library Type': 'Gene Expression',
			'Metric Name': 'Cells',
			'Metric Value': 1000
		} satisfies TransposedCsvRow;
		const table = csvTable({
			format: 'transposed_csv',
			data: [row, { ...row, 'Metric Value': 0.5 }]
		});

		expect(table?.columns.map((c) => c.label)).toEqual(Object.keys(row));
		expect(table?.columns.filter((c) => c.wrap).map((c) => c.label)).toEqual(['Group Name']);
		expect(texts(table)?.map((cells) => cells.at(-1))).toEqual(['1,000', '0.50']);
	});

	test('has no table for JSON', () => {
		expect(csvTable({ format: 'json', data: {} })).toBeUndefined();
	});
});
