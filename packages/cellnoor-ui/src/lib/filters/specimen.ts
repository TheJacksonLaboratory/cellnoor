import { onOrAfter, onOrBefore, type Parser } from './utils.ts';
import type {
	BlockEmbeddingMatrix,
	Fixative,
	Species,
	SpecimenPredicate,
	SpecimenType,
	ThermalPreservationMethod
} from 'cellnoor-client/cellnoor-types.ts';

export enum SpecimenFormFieldName {
	ProjectId = 'specimen.project_id',
	Name = 'specimen.name',
	Type = 'specimen.type',
	Species = 'specimen.species',
	EmbeddedIn = 'specimen.embedded_in',
	Fixative = 'specimen.fixative',
	ThermalPreservationMethod = 'specimen.thermal_preservation_method',
	Tissue = 'specimen.tissue',
	ReceivedFrom = 'specimen.received_or_created_from',
	ReceivedTo = 'specimen.received_or_created_to'
}

export const specimenFilterFieldParsers: Record<
	SpecimenFormFieldName,
	Parser<{ specimen: SpecimenPredicate }>
> = {
	'specimen.project_id': (v) => ({ specimen: { project_id: { in_unless_empty: v } } }),
	'specimen.name': (v) => ({ specimen: { name: { trgm_any_unless_empty: v } } }),
	'specimen.type': (v) => ({ specimen: { type: { in_unless_empty: v as SpecimenType[] } } }),
	'specimen.species': (v) => ({ specimen: { species: { in_unless_empty: v as Species[] } } }),
	'specimen.embedded_in': (v) => ({
		specimen: { embedded_in: { in_unless_empty: v as BlockEmbeddingMatrix[] } }
	}),
	'specimen.fixative': (v) => ({ specimen: { fixative: { in_unless_empty: v as Fixative[] } } }),
	'specimen.thermal_preservation_method': (v) => ({
		specimen: { thermal_preservation_method: { in_unless_empty: v as ThermalPreservationMethod[] } }
	}),
	'specimen.tissue': (v) => ({ specimen: { tissue: { trgm_any_unless_empty: v } } }),
	'specimen.received_or_created_from': (v) =>
		onOrAfter(v).map((exp) => ({ specimen: { received_or_created_at: exp } })),
	'specimen.received_or_created_to': (v) =>
		onOrBefore(v).map((exp) => ({ specimen: { received_or_created_at: exp } }))
};
