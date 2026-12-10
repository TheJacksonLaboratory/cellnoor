import { onOrAfter, onOrBefore, type Parser } from '#lib/filters/utils.ts';
import { SpecimenFormFieldName, specimenFilterFieldParsers } from '#lib/filters/specimen.ts';
import type {
	ChromiumDatasetPredicate,
	LibraryType,
	SampleMultiplexing
} from 'cellnoor-client/cellnoor-types.ts';

export enum FormFieldName {
	Name = 'name',
	AssayName = 'assay.name',
	AssayMultiplexingType = 'assay.multiplexing_type',
	AssayLibraryType = 'assay.library_type',
	DeliveredFrom = 'delivered_from',
	DeliveredTo = 'delivered_to'
}

export const datasetFilterFieldParsers: Record<
	FormFieldName | SpecimenFormFieldName,
	Parser<ChromiumDatasetPredicate>
> = {
	...specimenFilterFieldParsers,
	name: (v) => ({ name: { trgm_any_unless_empty: v } }),
	'assay.name': (v) => ({ tenx_assay: { name: { in_unless_empty: v } } }),
	'assay.multiplexing_type': (v) => ({
		tenx_assay: { sample_multiplexing: { in_unless_empty: v as SampleMultiplexing[] } }
	}),
	'assay.library_type': (v) => ({
		tenx_assay: { library_types: { overlaps_unless_empty: v as LibraryType[] } }
	}),
	delivered_from: (v) => onOrAfter(v).map((exp) => ({ delivered_at: exp })),
	delivered_to: (v) => onOrBefore(v).map((exp) => ({ delivered_at: exp }))
};
