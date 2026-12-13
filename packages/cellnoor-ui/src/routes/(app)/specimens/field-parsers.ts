import type { Parser } from '#lib/filters/utils.ts';
import type { SpecimenPredicate } from 'cellnoor-client/cellnoor-types.ts';

export enum FormFieldName {
	ReadableId = 'readable_id'
}

export const specimenListFilterFieldParsers: Record<FormFieldName, Parser<SpecimenPredicate>> = {
	readable_id: (v) => ({ readable_id: { trgm_any_unless_empty: v } })
};
