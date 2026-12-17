import { describe, expect, mock, test } from 'bun:test';
import type {
	ChromiumDatasetDetailed,
	KeySpecimenMetrics
} from 'cellnoor-client/cellnoor-types.ts';

mock.module('$app/paths', () => ({ resolve: (route: string) => route }));

const { datasetAttributes, libraryMetricViews, specimenMetricViews, uniqueLibraries } = await import('./columns.ts');

type Dataset = ChromiumDatasetDetailed;

const metrics = (specimen_name: string, renamed_metrics: KeySpecimenMetrics['renamed_metrics']) =>
	({ specimen_id: specimen_name, specimen_name, renamed_metrics }) as KeySpecimenMetrics;

const dataset = (fields: Partial<Dataset>) =>
	({ specimens: [], libraries: [], key_specimen_metrics: {}, key_library_metrics: {}, ...fields }) as Dataset;

describe('specimenMetricViews', () => {
	test('makes one view per library type, in the API order of library types', () => {
		const views = specimenMetricViews([
			dataset({
				key_specimen_metrics: {
					'Antibody Capture': [metrics('s1', { Reads: 1 })],
					'Gene Expression': [metrics('s1', { Cells: 1 })]
				}
			})
		]);

		expect(views.map((v) => [v.slug, v.label])).toEqual([
			['gene-expression', 'Gene Expression'],
			['antibody-capture', 'Antibody Capture']
		]);
	});

	test('unions metric names in first-seen order and picks decimals per column', () => {
		const [{ table }] = specimenMetricViews([
			dataset({
				name: 'd1',
				key_specimen_metrics: { 'Gene Expression': [metrics('s1', { Cells: 1000, Ratio: 1 })] }
			}),
			dataset({
				name: 'd2',
				key_specimen_metrics: { 'Gene Expression': [metrics('s2', { Ratio: 0.5, Reads: 7 })] }
			})
		]);

		expect(table.columns.map((c) => c.label)).toEqual(['Specimen', 'Cells', 'Ratio', 'Reads']);
		expect(table.rows.map((row) => table.columns.map((c) => c.text(row) ?? ''))).toEqual([
			['s1', '1,000', '1.00', ''],
			['s2', '', '0.50', '7']
		]);
	});

	test('adds a Dataset column only when a specimen name repeats', () => {
		const [{ table }] = specimenMetricViews([
			dataset({ name: 'd1', key_specimen_metrics: { 'Gene Expression': [metrics('s1', { Cells: 1 })] } }),
			dataset({ name: 'd2', key_specimen_metrics: { 'Gene Expression': [metrics('s1', { Cells: 2 })] } })
		]);

		expect(table.columns.map((c) => c.label)).toEqual(['Specimen', 'Dataset', 'Cells']);
		expect(table.rows.map((row) => table.columns[1].text(row))).toEqual(['d1', 'd2']);
	});
});

test('libraryMetricViews names each row by its library and links to it', () => {
	const [{ table }] = libraryMetricViews([
		dataset({
			key_library_metrics: {
				'Gene Expression': [
					{ library_id: 'l1', library_readable_id: 'L1', renamed_metrics: { Reads: 7 } }
				]
			}
		})
	]);

	expect(table.columns.map((c) => c.label)).toEqual(['Library', 'Reads']);
	expect(table.columns[0].text(table.rows[0])).toBe('L1');
	expect(table.columns[0].href?.(table.rows[0]) as string).toBe('/(app)/libraries/details?ids=l1');
});

test('uniqueLibraries keeps one entry per library id', () => {
	const library = (id: string) => ({ id }) as Dataset['libraries'][number];
	const libraries = uniqueLibraries([
		dataset({ libraries: [library('l1'), library('l2')] }),
		dataset({ libraries: [library('l1')] })
	]);

	expect(libraries.map((l) => l.id)).toEqual(['l1', 'l2']);
});

test('the iLab request column lists only string ids', () => {
	const iLab = datasetAttributes.find((c) => c.label === 'iLab request')!;
	const run = (additional_data: unknown) =>
		dataset({ chromium_run: { additional_data } as Dataset['chromium_run'] });

	expect(iLab.text(run({ ilab_request_ids: ['ilab1', 7, null, 'ilab2'] }))).toBe('ilab1, ilab2');
	expect(iLab.text(run({ ilab_request_ids: 'ilab1' }))).toBe('');
	expect(iLab.text(run(null))).toBe('');
});
