import { onOrAfter, onOrBefore, type Parser } from '#lib/filters/utils.ts';
import { SpecimenFormFieldName, specimenFilterFieldParsers } from '#lib/filters/specimen.ts';
import type { LibraryPredicate, LibraryType } from 'cellnoor-client/cellnoor-types.ts';

export enum FormFieldName {
	ReadableId = 'readable_id',
	Type = 'type',
	PreparedFrom = 'prepared_from',
	PreparedTo = 'prepared_to'
}

export const libraryFilterFieldParsers: Record<
	FormFieldName | SpecimenFormFieldName,
	Parser<LibraryPredicate>
> = {
	...specimenFilterFieldParsers,
	readable_id: (v) => ({ readable_id: { trgm_any_unless_empty: v } }),
	type: (v) => ({ cdna: { library_type: { in_unless_empty: v as LibraryType[] } } }),
	prepared_from: (v) => onOrAfter(v).map((exp) => ({ prepared_at: exp })),
	prepared_to: (v) => onOrBefore(v).map((exp) => ({ prepared_at: exp }))
};
