import {
	blockEmbeddingMatrixValues,
	libraryTypeValues,
	sampleMultiplexingValues,
	speciesValues,
	specimenTypeValues,
	type Fixative,
	type ThermalPreservationMethod
} from 'cellnoor-client/cellnoor-types.ts';
import {
	formatEmbeddingMatrix,
	formatFixative,
	formatLabel,
	formatSampleMultiplexing
} from '../format.ts';

function toDisplayMap<T extends string>(
	values: readonly T[],
	toText: (value: T) => string = formatLabel
) {
	return new Map(values.map((v) => [v, toText(v)]));
}

export const multiplexingTypes = toDisplayMap(sampleMultiplexingValues, formatSampleMultiplexing);

// Library types are already well-formatted
export const libraryTypes = toDisplayMap(libraryTypeValues, (v) => v);

export const specimenTypes = toDisplayMap(specimenTypeValues);

export const species = toDisplayMap(speciesValues);

export const fixatives = toDisplayMap(
	['dithiobis_succinimidylpropionate', 'formaldehyde_derivative'] satisfies Fixative[],
	formatFixative
);

export const embeddingMatrices = toDisplayMap(blockEmbeddingMatrixValues, formatEmbeddingMatrix);

export const thermalPreservationMethods = toDisplayMap([
	'controlled_rate_freezing',
	'flash_freezing'
] satisfies ThermalPreservationMethod[]);

export const staff = new Map([
	['true', 'Staff'],
	['false', 'Not staff']
]);
