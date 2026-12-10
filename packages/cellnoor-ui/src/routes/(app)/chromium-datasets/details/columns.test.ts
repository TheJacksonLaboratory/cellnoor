import { describe, expect, mock, test } from 'bun:test';
import type {
	ChromiumDatasetDetailed,
	KeySpecimenMetrics
} from 'cellnoor-client/cellnoor-types.ts';

mock.module('$app/paths', () => ({ resolve: (route: string) => route }));

const { datasetAttributes, metricViews, uniqueLibraries } = await import('./columns.ts');

type Dataset = ChromiumDatasetDetailed;

const metrics = (specimen_name: string, renamed_metrics: KeySpecimenMetrics['renamed_metrics']) =>
	({ specimen_id: specimen_name, specimen_name, renamed_metrics }) as KeySpecimenMetrics;

const dataset = (fields: Partial<Dataset>) =>
	({ specimens: [], libraries: [], key_metrics: {}, ...fields }) as Dataset;

describe('metricViews', () => {
	test('makes one view per library type, in the API order of library types', () => {
		const views = metricViews([
			dataset({
				key_metrics: {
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
		const [{ table }] = metricViews([
			dataset({
				name: 'd1',
				key_metrics: { 'Gene Expression': [metrics('s1', { Cells: 1000, Ratio: 1 })] }
			}),
			dataset({
				name: 'd2',
				key_metrics: { 'Gene Expression': [metrics('s2', { Ratio: 0.5, Reads: 7 })] }
			})
		]);

		expect(table.columns.map((c) => c.label)).toEqual(['Specimen', 'Cells', 'Ratio', 'Reads']);
		expect(table.rows.map((row) => table.columns.map((c) => c.text(row) ?? ''))).toEqual([
			['s1', '1,000', '1.00', ''],
			['s2', '', '0.50', '7']
		]);
	});

	test('adds a Dataset column only when a specimen name repeats', () => {
		const [{ table }] = metricViews([
			dataset({ name: 'd1', key_metrics: { 'Gene Expression': [metrics('s1', { Cells: 1 })] } }),
			dataset({ name: 'd2', key_metrics: { 'Gene Expression': [metrics('s1', { Cells: 2 })] } })
		]);

		expect(table.columns.map((c) => c.label)).toEqual(['Specimen', 'Dataset', 'Cells']);
		expect(table.rows.map((row) => table.columns[1].text(row))).toEqual(['d1', 'd2']);
	});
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
