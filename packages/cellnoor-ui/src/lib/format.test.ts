import { describe, expect, test } from 'bun:test';
import type { TenxAssay } from 'cellnoor-client/cellnoor-types.ts';
import {
	formatAssayWithMultiplexing,
	formatDate,
	formatEmbeddingMatrix,
	formatFixative,
	formatLabel,
	formatNumber,
	formatSampleMultiplexing,
	formatValue,
	needsDecimals
} from './format.ts';

test('formatDate writes the local date as YYYY-MM-DD', () => {
	expect(formatDate('2026-12-09T12:00:00Z')).toBe('2026-12-09');
});

describe('formatNumber', () => {
	test('writes integers with thousands separators', () => {
		expect(formatNumber(1234, false)).toBe('1,234');
		expect(formatNumber(0, false)).toBe('0');
	});

	test('writes two decimals for non-integers, or when asked', () => {
		expect(formatNumber(0.5, false)).toBe('0.50');
		expect(formatNumber(1234, true)).toBe('1,234.00');
	});

	test('keeps two significant digits for values below 0.01', () => {
		expect(formatNumber(0.004, true)).toBe('0.0040');
		expect(formatNumber(-0.00123, false)).toBe('-0.0012');
	});
});

describe('needsDecimals', () => {
	test('is true when a value has a fraction of at least 0.01', () => {
		expect(needsDecimals([1, 2.5])).toBe(true);
		expect(needsDecimals(['a', -0.25])).toBe(true);
	});

	test('ignores integers, tiny fractions and non-numbers', () => {
		expect(needsDecimals([1, 2, 0.004, 'a', null])).toBe(false);
		expect(needsDecimals([])).toBe(false);
	});
});

test('formatValue formats numbers and passes everything else through', () => {
	expect(formatValue(2, true)).toBe('2.00');
	expect(formatValue('text')).toBe('text');
	expect(formatValue(null)).toBeNull();
	expect(formatValue(undefined)).toBeUndefined();
});

test('formatLabel turns an enum value into sentence case', () => {
	expect(formatLabel('mus_musculus')).toBe('Mus musculus');
	expect(formatLabel('block')).toBe('Block');
});

test('enum formatters use abbreviations where they exist', () => {
	expect(formatFixative('dithiobis_succinimidylpropionate')).toBe('DSP');
	expect(formatFixative('formaldehyde_derivative')).toBe('Formaldehyde derivative');
	expect(formatEmbeddingMatrix('optimal_cutting_temperature_compound')).toBe('OCT');
	expect(formatEmbeddingMatrix('carboxymethyl_cellulose')).toBe('CMC');
	expect(formatEmbeddingMatrix('paraffin')).toBe('Paraffin');
	expect(formatSampleMultiplexing('on_chip_multiplexing')).toBe('OCM');
	expect(formatSampleMultiplexing('flex_barcode')).toBe('Flex barcode');
});

test('formatAssayWithMultiplexing adds the multiplexing only when there is one', () => {
	const assay = { name: 'Flex Gene Expression' } as TenxAssay;

	expect(formatAssayWithMultiplexing({ ...assay, sample_multiplexing: null })).toBe(
		'Flex Gene Expression'
	);
	expect(
		formatAssayWithMultiplexing({ ...assay, sample_multiplexing: 'on_chip_multiplexing' })
	).toBe('Flex Gene Expression (OCM)');
});
