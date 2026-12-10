import { describe, expect, mock, test } from 'bun:test';
import type {
	ChromiumDatasetDetailed,
	KeySpecimenMetrics,
	TaggedSpecimen
} from 'cellnoor-client/cellnoor-types.ts';

mock.module('$app/paths', () => ({ resolve: (route: string) => route }));

const { datasetAttributes, metricViews, specimenAttributes, uniqueLibraries, uniqueSpecimens } =
	await import('./columns.ts');

type Dataset = ChromiumDatasetDetailed;

const metrics = (specimen_name: string, renamed_metrics: KeySpecimenMetrics['renamed_metrics']) =>
	({ specimen_id: specimen_name, specimen_name, renamed_metrics }) as KeySpecimenMetrics;

const dataset = (fields: Partial<Dataset>) =>
	({ specimens: [], libraries: [], key_metrics: {}, ...fields }) as Dataset;

const specimen = (id: string, tag?: string) =>
	({ id, multiplexing_tag: tag ? { tag_id: tag } : null, ocm_barcode_id: null }) as TaggedSpecimen;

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
		const [view] = metricViews([
			dataset({
				name: 'd1',
				key_metrics: { 'Gene Expression': [metrics('s1', { Cells: 1000, Ratio: 1 })] }
			}),
			dataset({
				name: 'd2',
				key_metrics: { 'Gene Expression': [metrics('s2', { Ratio: 0.5, Reads: 7 })] }
			})
		]);

		expect(view.columns.map((c) => c.label)).toEqual(['Specimen', 'Cells', 'Ratio', 'Reads']);
		expect(view.rows.map((row) => view.columns.map((c) => c.text(row) ?? ''))).toEqual([
			['s1', '1,000', '1.00', ''],
			['s2', '', '0.50', '7']
		]);
	});

	test('adds a Dataset column only when a specimen name repeats', () => {
		const [view] = metricViews([
			dataset({ name: 'd1', key_metrics: { 'Gene Expression': [metrics('s1', { Cells: 1 })] } }),
			dataset({ name: 'd2', key_metrics: { 'Gene Expression': [metrics('s1', { Cells: 2 })] } })
		]);

		expect(view.columns.map((c) => c.label)).toEqual(['Specimen', 'Dataset', 'Cells']);
		expect(view.rows.map((row) => view.columns[1].text(row))).toEqual(['d1', 'd2']);
	});
});

test('uniqueSpecimens keeps one entry per specimen and multiplexing tag', () => {
	const specimens = uniqueSpecimens([
		dataset({ specimens: [specimen('a', 't1'), specimen('a', 't2')] }),
		dataset({ specimens: [specimen('a', 't1'), specimen('b')] })
	]);

	expect(specimens.map((s) => [s.id, s.multiplexing_tag?.tag_id])).toEqual([
		['a', 't1'],
		['a', 't2'],
		['b', undefined]
	]);
});

test('uniqueLibraries keeps one entry per library id', () => {
	const library = (id: string) => ({ id }) as Dataset['libraries'][number];
	const libraries = uniqueLibraries([
		dataset({ libraries: [library('l1'), library('l2')] }),
		dataset({ libraries: [library('l1')] })
	]);

	expect(libraries.map((l) => l.id)).toEqual(['l1', 'l2']);
});

test('the Given to column names the person and the date, or nothing if the person is unknown', () => {
	const people = new Map([['p1', { name: 'Ada' }]]);
	const givenTo = specimenAttributes(new Map(), people).find((c) => c.label === 'Given to')!;
	const given = (given_to: string) =>
		({ given_to, given_at: '2026-12-09T12:00:00Z' }) as TaggedSpecimen;

	expect(givenTo.text(given('p1'))).toBe('Ada on 2026-12-09');
	expect(givenTo.text(given('nobody'))).toBeNull();
});

test('the iLab request column lists only string ids', () => {
	const iLab = datasetAttributes.find((c) => c.label === 'iLab request')!;
	const run = (additional_data: unknown) =>
		dataset({ chromium_run: { additional_data } as Dataset['chromium_run'] });

	expect(iLab.text(run({ ilab_request_ids: ['ilab1', 7, null, 'ilab2'] }))).toBe('ilab1, ilab2');
	expect(iLab.text(run({ ilab_request_ids: 'ilab1' }))).toBe('');
	expect(iLab.text(run(null))).toBe('');
});
