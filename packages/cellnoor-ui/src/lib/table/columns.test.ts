import { describe, expect, test } from 'bun:test';
import { partition, type Column } from './columns.ts';

type Row = { name: string; tissue: string | null; notes: string };

const name: Column<Row> = {
	group: 'Sample',
	label: 'Specimen name',
	shortLabel: 'Name',
	text: (r) => r.name,
	italic: true
};
const tissue: Column<Row> = { label: 'Tissue', text: (r) => r.tissue };
const notes: Column<Row> = { label: 'Notes', text: (r) => r.notes };

describe('partition', () => {
	test('turns a column with one value in every row into a fact', () => {
		const rows = [
			{ name: 'a', tissue: 'liver', notes: '' },
			{ name: 'a', tissue: 'liver', notes: '' }
		];

		expect(partition(rows, [name, tissue])).toEqual({
			shared: [
				{ group: 'Sample', label: 'Name', value: 'a', italic: true },
				{ group: undefined, label: 'Tissue', value: 'liver', italic: undefined }
			],
			varying: []
		});
	});

	test('keeps columns that differ, in their original order', () => {
		const rows = [
			{ name: 'a', tissue: 'liver', notes: '' },
			{ name: 'b', tissue: 'lung', notes: '' }
		];

		expect(partition(rows, [tissue, name]).varying).toEqual([tissue, name]);
	});

	test('treats a column that is empty in only some rows as varying', () => {
		const rows = [
			{ name: 'a', tissue: null, notes: '' },
			{ name: 'a', tissue: 'liver', notes: '' }
		];

		expect(partition(rows, [tissue]).varying).toEqual([tissue]);
	});

	test('drops a column that is null or empty in every row', () => {
		const rows = [
			{ name: 'a', tissue: null, notes: '' },
			{ name: 'b', tissue: null, notes: '' }
		];

		expect(partition(rows, [tissue, notes])).toEqual({ shared: [], varying: [] });
	});

	test('returns nothing for no rows', () => {
		expect(partition([], [name, tissue])).toEqual({ shared: [], varying: [] });
	});
});
