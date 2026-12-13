import { expect, mock, test } from 'bun:test';
import type { SpecimenDetailed } from 'cellnoor-client/cellnoor-types.ts';

type SpecimenMeasurement = SpecimenDetailed['measurements'][number];

mock.module('$app/paths', () => ({ resolve: (route: string) => route }));

const { measurementViews } = await import('./columns.ts');

const measurement = (data: SpecimenMeasurement['data']) =>
	({ measured_at: '2026-12-09T12:00:00Z', measured_by: 'p1', data }) as SpecimenMeasurement;
const specimen = (name: string, measurements: SpecimenMeasurement[]) =>
	({ id: name, name, measurements }) as SpecimenDetailed;

test('measurementViews makes one view per measured quantity and splits rows by quantity', () => {
	const views = measurementViews(
		[
			specimen('s1', [measurement({ quantity: 'RIN', value: 7, instrument_name: 'TapeStation' })]),
			specimen('s2', [
				measurement({ quantity: 'DV200', value: 85, instrument_name: null }),
				measurement({ quantity: 'RIN', value: 8.5, instrument_name: 'TapeStation' })
			])
		],
		new Map([['p1', { name: 'Ada' }]])
	);

	expect(views.map((v) => [v.slug, v.label])).toEqual([
		['dv200', 'DV200 measurements'],
		['rin', 'RIN measurements']
	]);

	expect(views[1].table.columns.map((c) => c.label)).toEqual([
		'Specimen',
		'Measured',
		'Measured by',
		'Instrument',
		'RIN'
	]);

	const cells = views.map(({ table }) =>
		table.rows.map((row) => table.columns.map((c) => c.text(row)))
	);

	expect(cells[0]).toEqual([['s2', '2026-12-09', 'Ada', null, '85']]);
	expect(cells[1]).toEqual([
		['s1', '2026-12-09', 'Ada', 'TapeStation', '7.00'],
		['s2', '2026-12-09', 'Ada', 'TapeStation', '8.50']
	]);
});

test('measurementViews makes no views when nothing was measured', () => {
	expect(measurementViews([specimen('s1', [])], new Map())).toEqual([]);
});
