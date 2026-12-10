import type { SampleMultiplexing, TenxAssay } from 'cellnoor-client/cellnoor-types.ts';

// en-CA formats dates as YYYY-MM-DD in the local time zone
const DATE_FORMATTER = new Intl.DateTimeFormat('en-CA', {
	year: 'numeric',
	month: '2-digit',
	day: '2-digit'
});

export function formatDate(datetime: string) {
	return DATE_FORMATTER.format(new Date(datetime));
}

const INTEGER_FORMATTER = new Intl.NumberFormat('en-US');
const DECIMAL_FORMATTER = new Intl.NumberFormat('en-US', {
	minimumFractionDigits: 2,
	maximumFractionDigits: 2
});

export function needsDecimals(values: unknown[]) {
	return values.some((v) => typeof v === 'number' && !Number.isInteger(v) && Math.abs(v) >= 0.01);
}

export function formatNumber(n: number, decimals: boolean) {
	if (n !== 0 && Math.abs(n) < 0.01) {
		return n.toPrecision(2);
	}

	return (Number.isInteger(n) && !decimals ? INTEGER_FORMATTER : DECIMAL_FORMATTER).format(n);
}

export function formatValue(value: string | number | null | undefined, decimals = false) {
	return typeof value === 'number' ? formatNumber(value, decimals) : value;
}

export function formatEnum(s: string) {
	return s.replaceAll('_', ' ');
}

export function formatLabel(s: string) {
	return s.charAt(0).toUpperCase() + formatEnum(s.slice(1));
}

export function formatFixative(fixative: string) {
	return fixative === 'dithiobis_succinimidylpropionate' ? 'DSP' : formatLabel(fixative);
}

export function formatEmbeddingMatrix(em: string) {
	switch (em) {
		case 'optimal_cutting_temperature_compound':
			return 'OCT';
		case 'carboxymethyl_cellulose':
			return 'CMC';
		default:
			return formatLabel(em);
	}
}

export function formatSampleMultiplexing(sampleMultiplexing: SampleMultiplexing) {
	return sampleMultiplexing === 'on_chip_multiplexing' ? 'OCM' : formatLabel(sampleMultiplexing);
}

export function formatAssayWithMultiplexing({
	name,
	sample_multiplexing
}: Pick<TenxAssay, 'name' | 'sample_multiplexing'>) {
	if (!sample_multiplexing) {
		return name;
	}

	return `${name} (${formatSampleMultiplexing(sample_multiplexing)})`;
}
