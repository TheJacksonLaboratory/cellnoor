use std::collections::HashMap;

use cellnoor_types::{
    cdna::creation::LibraryType,
    chromium_dataset::{
        ChromiumDatasetParsedFileData, ChromiumDatasetParsedFileRecord, KeyLibraryMetrics,
        KeySpecimenMetrics,
    },
    chromium_run::creation::ocm::OcmBarcodeId,
    library::SavedLibraryRecord,
    nonempty::NonemptyString,
    specimen::SavedSpecimenRecord,
    suspension_pool::SavedTaggedSpecimenRecord,
};
use csvranger::TenxCsvValue;
use indexmap::IndexMap;
use strum::VariantArray;

use self::{
    standard_csv::extract_key_metrics_from_standard_csv,
    transposed_csv::extract_key_metrics_from_transposed_csv,
};

mod renamed_metrics;
mod standard_csv;
mod transposed_csv;

static PSEUDO_BARCODE: &str = "specimen";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum MetricTarget<'a> {
    Library,
    Specimen { barcode: &'a str },
}

struct ExtractedMetric<'a> {
    library_type: LibraryType,
    target: MetricTarget<'a>,
    renamed_metric: &'static str,
    metric_value: &'a TenxCsvValue,
}

type MetricsByTarget<'a> =
    HashMap<(LibraryType, MetricTarget<'a>), IndexMap<&'static str, TenxCsvValue>>;

pub(super) fn build_key_metrics(
    specimens: &[SavedTaggedSpecimenRecord],
    libraries: &[SavedLibraryRecord],
    parsed_files: &[ChromiumDatasetParsedFileRecord],
    pipeline: &str,
    pipeline_command: &str,
) -> (
    IndexMap<LibraryType, Vec<KeySpecimenMetrics>>,
    IndexMap<LibraryType, Vec<KeyLibraryMetrics>>,
) {
    let extracted_metrics =
        extract_metrics_from_parsed_files(parsed_files, pipeline, pipeline_command);
    let mut metrics_by_target = group_metrics_by_target(extracted_metrics);

    (
        key_specimen_metrics(specimens, &mut metrics_by_target),
        key_library_metrics(libraries, &mut metrics_by_target),
    )
}

fn extract_metrics_from_parsed_files<'a>(
    parsed_files: &'a [ChromiumDatasetParsedFileRecord],
    pipeline: &str,
    pipeline_command: &str,
) -> impl Iterator<Item = ExtractedMetric<'a>> {
    use ChromiumDatasetParsedFileData::{Json, StandardCsv, TransposedCsv};

    let extract = |ChromiumDatasetParsedFileRecord {
                       data: postgres_types::Json(d),
                       ..
                   }: &'a ChromiumDatasetParsedFileRecord| {
        match d {
            StandardCsv { data, .. } => {
                extract_key_metrics_from_standard_csv(data, pipeline, pipeline_command)
                    .map(either::Left)
            }
            TransposedCsv { data } => {
                Some(either::Right(extract_key_metrics_from_transposed_csv(data)))
            }
            // We get everything we need from the CSVs
            Json { .. } => None,
        }
    };

    parsed_files.iter().filter_map(extract).flatten()
}

fn group_metrics_by_target<'a>(
    extracted_metrics: impl Iterator<Item = ExtractedMetric<'a>>,
) -> MetricsByTarget<'a> {
    let mut metrics_by_target = MetricsByTarget::new();

    for ExtractedMetric {
        library_type,
        target,
        renamed_metric,
        metric_value,
    } in extracted_metrics
    {
        metrics_by_target
            .entry((library_type, target))
            .or_default()
            .insert(renamed_metric, metric_value.clone());
    }

    metrics_by_target
}

fn key_specimen_metrics<'a>(
    specimens: &'a [SavedTaggedSpecimenRecord],
    metrics_by_target: &mut MetricsByTarget<'a>,
) -> IndexMap<LibraryType, Vec<KeySpecimenMetrics>> {
    let take_specimen_metrics =
        |(library_type, specimen): (LibraryType, &'a SavedTaggedSpecimenRecord)| {
            let target = MetricTarget::Specimen {
                barcode: specimen_barcode(specimen),
            };
            let renamed_metrics = metrics_by_target.remove(&(library_type, target))?;

            let SavedSpecimenRecord {
                id,
                readable_id,
                name,
                ..
            } = &specimen.specimen;

            Some((
                library_type,
                KeySpecimenMetrics {
                    specimen_id: **id,
                    specimen_readable_id: readable_id.clone(),
                    specimen_name: name.clone(),
                    renamed_metrics,
                },
            ))
        };

    let specimen_for_each_library_type = LibraryType::VARIANTS.iter().flat_map(|&library_type| {
        specimens
            .iter()
            .map(move |specimen| (library_type, specimen))
    });

    group_by_library_type(specimen_for_each_library_type.filter_map(take_specimen_metrics))
}

fn key_library_metrics(
    libraries: &[SavedLibraryRecord],
    metrics_by_target: &mut MetricsByTarget<'_>,
) -> IndexMap<LibraryType, Vec<KeyLibraryMetrics>> {
    let take_library_metrics = |library: &SavedLibraryRecord| {
        let renamed_metrics = metrics_by_target.remove(&(library.type_, MetricTarget::Library))?;

        Some((
            library.type_,
            KeyLibraryMetrics {
                library_id: *library.id,
                library_readable_id: library.readable_id.clone(),
                renamed_metrics,
            },
        ))
    };

    group_by_library_type(libraries.iter().filter_map(take_library_metrics))
}

fn group_by_library_type<M>(
    key_metrics: impl Iterator<Item = (LibraryType, M)>,
) -> IndexMap<LibraryType, Vec<M>> {
    let mut grouped: IndexMap<LibraryType, Vec<M>> = IndexMap::new();

    for (library_type, metrics) in key_metrics {
        grouped.entry(library_type).or_default().push(metrics);
    }

    grouped.sort_keys();

    grouped
}

fn specimen_barcode(
    SavedTaggedSpecimenRecord {
        multiplexing_tag,
        ocm_barcode_id,
        ..
    }: &SavedTaggedSpecimenRecord,
) -> &str {
    multiplexing_tag
        .as_ref()
        .map(|m| &m.tag_id)
        .map(NonemptyString::as_ref)
        .or(ocm_barcode_id.as_ref().map(OcmBarcodeId::as_ref))
        .unwrap_or(PSEUDO_BARCODE)
}

#[cfg(test)]
mod tests {
    use cellnoor_types::{
        cdna::creation::LibraryType::{self, ChromatinAccessibility, GeneExpression},
        chromium_dataset::ChromiumDatasetParsedFileRecord,
    };
    use indexmap::IndexMap;
    use postgres_types::Json;
    use pretty_assertions::assert_eq;
    use strum::VariantArray;
    use uuid::Uuid;

    use super::{
        MetricTarget, PSEUDO_BARCODE, extract_metrics_from_parsed_files, group_by_library_type,
        group_metrics_by_target, renamed_metrics::*,
    };
    use crate::{
        handlers::chromium_datasets::upload_files::write_to_db::parse_csv,
        state::dev_util::ToNonemptyString,
    };

    const SINGLEPLEX_QC_SAMPLE_METRICS: &[u8] = include_bytes!(
        "../upload_files/test-data/cellranger_multi/gex/\
         SOD1_G93A_mouse_spinal_cord_P112_specimen_1_Multiplex_qc_sample_metrics.csv"
    );

    const FLEX_METRICS_SUMMARY: &[u8] = include_bytes!(
        "../upload_files/test-data/cellranger_multi/gex/per_sample_outs/sample/\
         4plex_rat_liver_kidney_lgintest_testis_CF_RatLiver_A-A03_metrics_summary.csv"
    );

    fn parsed_file(path: &str, data: &[u8]) -> ChromiumDatasetParsedFileRecord {
        ChromiumDatasetParsedFileRecord {
            dataset_id: Uuid::nil(),
            path: path.to_nonempty_string(),
            data: Json(parse_csv(data).unwrap()),
        }
    }

    const ATAC_SUMMARY: &[u8] = include_bytes!(
        "../upload_files/test-data/cellranger-atac_count/\
         8k_mouse_cortex_ATACv2_nextgem_Chromium_Controller_summary.csv"
    );

    const ARC_SUMMARY: &[u8] = include_bytes!(
        "../upload_files/test-data/cellranger-arc_count/5k_Mouse_Kidney_MO_gemx_summary.csv"
    );

    fn key_metric_names(
        pipeline: &str,
        pipeline_command: &str,
        file: &[u8],
        targets: &[MetricTarget<'static>],
    ) -> IndexMap<LibraryType, Vec<(MetricTarget<'static>, Vec<&'static str>)>> {
        let parsed_files = [parsed_file("metrics.csv", file)];

        let extracted_metrics =
            extract_metrics_from_parsed_files(&parsed_files, pipeline, pipeline_command);
        let mut metrics_by_target = group_metrics_by_target(extracted_metrics);

        let take_metric_names = |(library_type, target): (LibraryType, MetricTarget<'static>)| {
            let renamed_metrics = metrics_by_target.remove(&(library_type, target))?;

            Some((
                library_type,
                (target, renamed_metrics.into_keys().collect()),
            ))
        };

        let target_for_each_library_type = LibraryType::VARIANTS
            .iter()
            .flat_map(|&library_type| targets.iter().map(move |&target| (library_type, target)));

        group_by_library_type(target_for_each_library_type.filter_map(take_metric_names))
    }

    #[test]
    fn cellranger_atac_count_key_metrics() {
        let specimen = MetricTarget::Specimen {
            barcode: PSEUDO_BARCODE,
        };

        let expected = IndexMap::from([(
            ChromatinAccessibility,
            vec![
                (
                    specimen,
                    vec![
                        ESTIMATED_NUMBER_OF_CELLS,
                        MEDIAN_HIGH_QUALITY_FRAGMENTS_PER_CELL,
                    ],
                ),
                (
                    MetricTarget::Library,
                    vec![
                        GENOME_MAPPING_RATE,
                        BULK_LIBRARY_COMPLEXITY,
                        FRACTION_OF_GENOME_IN_PEAKS,
                        FRACTION_OF_HIGH_QUALITY_FRAGMENTS_IN_CELLS,
                        FRACTION_OF_FRAGMENTS_OVERLAPPING_TSS,
                        FRACTION_OF_FRAGMENTS_OVERLAPPING_PEAKS,
                        MEAN_READS_PER_CELL,
                        FRACTION_OF_TRANSPOSITION_EVENTS_IN_PEAKS_IN_CELLS,
                        PERCENT_DUPLICATES,
                        SEQUENCED_READ_PAIRS,
                        TSS_ENRICHMENT_SCORE,
                        FRACTION_OF_BARCODES_WHICH_ARE_VALID,
                    ],
                ),
            ],
        )]);

        assert_eq!(
            key_metric_names(
                "cellranger-atac",
                "count",
                ATAC_SUMMARY,
                &[specimen, MetricTarget::Library]
            ),
            expected
        );
    }

    #[test]
    fn cellranger_arc_count_key_metrics() {
        let specimen = MetricTarget::Specimen {
            barcode: PSEUDO_BARCODE,
        };

        let expected = IndexMap::from([
            (
                GeneExpression,
                vec![
                    (
                        specimen,
                        vec![
                            ESTIMATED_NUMBER_OF_CELLS,
                            MEDIAN_UMI_COUNTS_PER_CELL,
                            MEDIAN_GENES_PER_CELL,
                            TOTAL_GENES_DETECTED,
                        ],
                    ),
                    (
                        MetricTarget::Library,
                        vec![
                            FRACTION_OF_TRANSCRIPTOMIC_READS_IN_CELLS,
                            MEAN_READS_PER_CELL,
                            SEQUENCING_SATURATION,
                            ANTISENSE_MAPPING_RATE,
                            EXONIC_REGION_MAPPING_RATE,
                            GENOME_MAPPING_RATE,
                            INTERGENIC_REGION_MAPPING_RATE,
                            INTRONIC_REGION_MAPPING_RATE,
                            TRANSCRIPTOME_MAPPING_RATE,
                            SEQUENCED_READ_PAIRS,
                            FRACTION_OF_BARCODES_WHICH_ARE_VALID,
                        ],
                    ),
                ],
            ),
            (
                ChromatinAccessibility,
                vec![
                    (specimen, vec![MEDIAN_HIGH_QUALITY_FRAGMENTS_PER_CELL]),
                    (
                        MetricTarget::Library,
                        vec![
                            GENOME_MAPPING_RATE,
                            FRACTION_OF_GENOME_IN_PEAKS,
                            FRACTION_OF_HIGH_QUALITY_FRAGMENTS_IN_CELLS,
                            FRACTION_OF_FRAGMENTS_OVERLAPPING_TSS,
                            FRACTION_OF_FRAGMENTS_OVERLAPPING_PEAKS,
                            FRACTION_OF_TRANSPOSITION_EVENTS_IN_PEAKS_IN_CELLS,
                            MEAN_READS_PER_CELL,
                            PERCENT_DUPLICATES,
                            SEQUENCED_READ_PAIRS,
                            TSS_ENRICHMENT_SCORE,
                            FRACTION_OF_BARCODES_WHICH_ARE_VALID,
                        ],
                    ),
                ],
            ),
        ]);

        assert_eq!(
            key_metric_names(
                "cellranger-arc",
                "count",
                ARC_SUMMARY,
                &[specimen, MetricTarget::Library]
            ),
            expected
        );
    }

    #[test]
    fn cellranger_multi_singleplex_key_metrics() {
        let specimen = MetricTarget::Specimen {
            barcode: PSEUDO_BARCODE,
        };

        let expected = IndexMap::from([(
            GeneExpression,
            vec![(
                specimen,
                vec![
                    ESTIMATED_NUMBER_OF_CELLS,
                    MEDIAN_GENES_PER_CELL,
                    MEDIAN_UMI_COUNTS_PER_CELL,
                    TOTAL_GENES_DETECTED,
                    FRACTION_OF_TRANSCRIPTOMIC_READS_IN_CELLS,
                ],
            )],
        )]);

        assert_eq!(
            key_metric_names(
                "cellranger",
                "multi",
                SINGLEPLEX_QC_SAMPLE_METRICS,
                &[specimen, MetricTarget::Library]
            ),
            expected
        );
    }

    #[test]
    fn cellranger_multi_flex_key_metrics() {
        let targets =
            ["A-A03", "A-B03", "A-C03", "A-D03"].map(|barcode| MetricTarget::Specimen { barcode });

        let expected = IndexMap::from([(
            GeneExpression,
            targets
                .map(|target| (target, vec![ESTIMATED_NUMBER_OF_CELLS]))
                .to_vec(),
        )]);

        assert_eq!(
            key_metric_names("cellranger", "multi", FLEX_METRICS_SUMMARY, &targets),
            expected
        );
    }
}
