use cellnoor_types::chromium_dataset::{MetricGroupType, TransposedCsvRow};

use super::{ExtractedMetric, MetricTarget, renamed_metrics::*};

pub(super) fn extract_key_metrics_from_transposed_csv(
    csv: &[TransposedCsvRow],
) -> impl Iterator<Item = ExtractedMetric<'_>> {
    csv.iter().filter_map(extract_metric_from_row)
}

fn extract_metric_from_row(
    TransposedCsvRow {
        library_type,
        grouped_by,
        group_name,
        metric_name: old_name,
        metric_value,
        ..
    }: &TransposedCsvRow,
) -> Option<ExtractedMetric<'_>> {
    let target = metric_target((*grouped_by)?, group_name)?;

    TRANSPOSED_CSV_METRICS_RENAMING
        .get(old_name)
        .map(|renamed_metric| ExtractedMetric {
            library_type: *library_type,
            target,
            renamed_metric,
            metric_value,
        })
}

fn metric_target(grouped_by: MetricGroupType, group_name: &str) -> Option<MetricTarget<'_>> {
    match grouped_by {
        MetricGroupType::CmoName
        | MetricGroupType::OcmBarcodeId
        | MetricGroupType::ProbeBarcodeId => Some(MetricTarget::Specimen {
            barcode: group_name,
        }),
        MetricGroupType::PhysicalLibraryId => Some(MetricTarget::Library),
        MetricGroupType::FastqId => None,
    }
}

static TRANSPOSED_CSV_METRICS_RENAMING: phf::Map<&'static str, &'static str> = phf::phf_map! {
    "Cells per OCM barcode" => ESTIMATED_NUMBER_OF_CELLS,
    "Cells per probe barcode" => ESTIMATED_NUMBER_OF_CELLS,
    "Median UMI counts per cell" => MEDIAN_UMI_COUNTS_PER_CELL,
    "Fraction reads in cell-associated barcodes" => FRACTION_OF_READS_IN_CELLS,
    "Cells with productive V-J spanning pair" => FRACTION_OF_CELLS_WITH_PRODUCTIVE_VJ_SPANNING_PAIR,
    "Fraction reads in cells" => FRACTION_OF_READS_IN_CELLS,
    "Reads mapped to any V(D)J gene" => VDJ_GENE_MAPPING_RATE,
    "VDJ cells" => ESTIMATED_NUMBER_OF_CELLS,
    "Confidently mapped to exonic regions" => EXONIC_REGION_MAPPING_RATE,
    "Confidently mapped to genome" => GENOME_MAPPING_RATE,
    "Cells" => ESTIMATED_NUMBER_OF_CELLS,
    "VDJ Cells" => ESTIMATED_NUMBER_OF_CELLS,
    "Confidently mapped to transcriptome" => TRANSCRIPTOME_MAPPING_RATE,
    "Number of reads" => NUMBER_OF_READS,
    "Valid UMI Sequences" => FRACTION_OF_UMIS_WHICH_ARE_VALID,
    "Valid UMIs" => FRACTION_OF_UMIS_WHICH_ARE_VALID,
    "Confidently mapped to intronic regions" => INTRONIC_REGION_MAPPING_RATE,
    "Valid barcodes" => FRACTION_OF_BARCODES_WHICH_ARE_VALID,
    "Estimated number of cells" => ESTIMATED_NUMBER_OF_CELLS,
    "Number of reads in the library" => NUMBER_OF_READS,
    "Confidently mapped reads in cells" => FRACTION_OF_TRANSCRIPTOMIC_READS_IN_CELLS,
    "Cells with productive V-J spanning (TRA, TRB) pair" => FRACTION_OF_CELLS_WITH_PRODUCTIVE_VJ_SPANNING_PAIR,
    "Mean reads per cell" => MEAN_READS_PER_CELL,
    "Reads confidently mapped to filtered probe set" => FRACTION_OF_READS_MAPPED_TO_FILTERED_PROBE_SET,
    "Cells with productive TRA contig" => FRACTION_OF_CELLS_WITH_PRODUCTIVE_TRA_CONTIG,
    "Cells with productive TRB contig" => FRACTION_OF_CELLS_WITH_PRODUCTIVE_TRB_CONTIG,
    "Reads mapped to TRA" => FRACTION_OF_READS_MAPPED_TO_TRA,
    "Reads mapped to TRB" => FRACTION_OF_READS_MAPPED_TO_TRB,
    "Reads half-mapped to probe set" => FRACTION_OF_READS_HALF_MAPPED_TO_PROBE_SET,
    "Cell-associated barcodes not assigned any CMOs" => NUMBER_OF_CELLS_WITHOUT_CMOS,
    "Cell-associated barcodes identified as multiplets" => NUMBER_OF_MULTIPLETS,
    "Reads split-mapped to probe set" => FRACTION_OF_READS_SPLIT_MAPPED_TO_PROBE_SET,
    "Confidently mapped antisense" => ANTISENSE_MAPPING_RATE,

    // These are intentionally skipped but left as comments to document what we don't care about

    // "Fraction of initial cell barcodes passing high occupancy GEM filtering" => "",
    // "Mean used reads per cell" => "",
    // "Mapped to genome" => "",
    // "Fraction reads from multiplets" => "",
    // "Cells detected in other samples" => "",
    // "Cells assigned to this sample" => "",
    // "Fraction CMO reads" => "",
    // "Cells detected in this sample" => "",
    // "Confidently mapped to intergenic regions" => "",
    // "Sequencing saturation" => "",
    // "Cells assigned to a sample" => "",
    // "Fraction CMO reads usable" => "",
    // "Reads confidently mapped to probe set" => "",
    // "Reads mapped to probe set" => "",
    // "Fraction unrecognized CMO" => "",
    // "Mean reads per cell-associated barcode" => "",
    // "Cells assigned to other samples" => "",
    // "Valid GEM barcodes" => "",
    // "Valid probe barcodes" => "",
};
