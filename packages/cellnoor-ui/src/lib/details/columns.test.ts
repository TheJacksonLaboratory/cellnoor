import { expect, mock, test } from 'bun:test';
import type { TaggedSpecimen } from 'cellnoor-client/cellnoor-types.ts';
import type { LibraryDetailed } from './library.ts';

type LibraryMeasurement = LibraryDetailed['measurements'][number];

mock.module('$app/paths', () => ({ resolve: (route: string) => route }));

const { measurementViews, specimenAttributes, uniqueSpecimens } = await import('./columns.ts');

const specimen = (id: string, tag?: string) =>
	({ id, multiplexing_tag: tag ? { tag_id: tag } : null, ocm_barcode_id: null }) as TaggedSpecimen;

test('uniqueSpecimens keeps one entry per specimen and multiplexing tag', () => {
	const specimens = uniqueSpecimens([
		{ specimens: [specimen('a', 't1'), specimen('a', 't2')] },
		{ specimens: [specimen('a', 't1'), specimen('b')] }
	]);

	expect(specimens.map((s) => [s.id, s.multiplexing_tag?.tag_id])).toEqual([
		['a', 't1'],
		['a', 't2'],
		['b', undefined]
	]);
});

test('the Given to column names the person and the date, or nothing if the person is unknown', () => {
	const people = new Map([['p1', { name: 'Ada' }]]);
	const givenTo = specimenAttributes(new Map(), people).find((c) => c.label === 'Given to')!;
	const given = (given_to: string) =>
		({ given_to, given_at: '2026-12-09T12:00:00Z' }) as TaggedSpecimen;

	expect(givenTo.text(given('p1'))).toBe('Ada on 2026-12-09');
	expect(givenTo.text(given('nobody'))).toBeNull();
});

test('measurementViews makes one view per measured method and splits rows by method', () => {
	const concentration = (value: number) => ({ value }) as never;
	const measurement = (data: LibraryMeasurement['data']) =>
		({ measured_at: '2026-12-09T12:00:00Z', measured_by: 'p1', data }) as LibraryMeasurement;
	const library = (readable_id: string, measurements: LibraryMeasurement[]) =>
		({ id: readable_id, readable_id, measurements }) as LibraryDetailed;

	const fluorometric = (value: number) =>
		measurement({
			type: 'fluorometric',
			instrument_name: 'Qubit',
			concentration: concentration(value)
		});

	const views = measurementViews(
		[
			library('l1', [fluorometric(2)]),
			library('l2', [
				measurement({
					type: 'electrophoretic',
					instrument_name: 'TapeStation',
					concentration: concentration(1500),
					mean_size_bp: 450,
					sizing_range: [200, 1000]
				}),
				fluorometric(3.5)
			])
		],
		new Map([['p1', { name: 'Ada' }]])
	);

	expect(views.map((v) => [v.slug, v.label])).toEqual([
		['electrophoretic', 'Electrophoretic measurements'],
		['fluorometric', 'Fluorometric measurements']
	]);

	const cells = views.map(({ table }) =>
		table.rows.map((row) => table.columns.map((c) => c.text(row)))
	);

	expect(views[0].table.columns.map((c) => c.label)).toEqual([
		'Library',
		'Measured',
		'Measured by',
		'Instrument',
		'Concentration (pg/µl)',
		'Mean size (bp)',
		'Sizing range (bp)'
	]);
	expect(cells[0]).toEqual([
		['l2', '2026-12-09', 'Ada', 'TapeStation', '1,500', '450', '200–1000']
	]);
	expect(cells[1]).toEqual([
		['l1', '2026-12-09', 'Ada', 'Qubit', '2.00'],
		['l2', '2026-12-09', 'Ada', 'Qubit', '3.50']
	]);
});

test('measurementViews makes no views when nothing was measured', () => {
	expect(measurementViews([{ measurements: [] } as unknown as LibraryDetailed], new Map())).toEqual(
		[]
	);
});
