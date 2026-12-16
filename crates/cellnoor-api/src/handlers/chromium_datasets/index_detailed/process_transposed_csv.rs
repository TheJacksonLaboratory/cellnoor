use cellnoor_types::{
    cdna::creation::LibraryType,
    chromium_dataset::{MetricGroupType, TransposedCsvRow},
};

use super::renamed_specimen_metrics::*;
use crate::handlers::chromium_datasets::index_detailed::{ExtractedMetric, MetricTarget};

pub(super) fn extract_key_metrics_from_transposed_csv(
    csv: &[TransposedCsvRow],
) -> impl Iterator<Item = ExtractedMetric<'_>> {
    csv.iter().filter_map(extract_info_from_row)
}

fn extract_info_from_row(
    TransposedCsvRow {
        library_type,
        grouped_by,
        group_name,
        metric_name: old_name,
        metric_value,
        ..
    }: &TransposedCsvRow,
) -> Option<ExtractedMetric<'_>> {
    let grouped_by = grouped_by.as_ref()?;

    let (target) = match grouped_by {
        MetricGroupType::CmoName
        | MetricGroupType::OcmBarcodeId
        | MetricGroupType::ProbeBarcodeId => {
            (MetricTarget::Specimen {
                barcode: group_name,
            })
        }
        MetricGroupType::PhysicalLibraryId => (MetricTarget::Library),
        _ => {
            return None;
        }
    };

    TRANSPOSED_CSV_METRICS_RENAMING
        .get(old_name)
        .map(|renamed_metric| ExtractedMetric {
            library_type: *library_type,
            target,
            renamed_metric,
            metric_value,
        })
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
    "Fraction of initial cell barcodes passing high occupancy GEM filtering" => "",
    "Mean used reads per cell" => "",
    "Cells" => ESTIMATED_NUMBER_OF_CELLS,
    "Mapped to genome" => "",
    "Reads half-mapped to probe set" => "",
    "Fraction reads from multiplets" => "",
    "Cell-associated barcodes not assigned any CMOs" => "",
    "Cell-associated barcodes identified as multiplets" => "",
    "Cells detected in other samples" => "",
    "VDJ Cells" => ESTIMATED_NUMBER_OF_CELLS,
    "Cells assigned to this sample" => "",
    "Fraction CMO reads" => "",
    "Confidently mapped to transcriptome" => TRANSCRIPTOME_MAPPING_RATE,
    "Number of reads" => NUMBER_OF_READS,
    "Cells detected in this sample" => "",
    "Cells with productive TRA contig" => "",
    "Valid UMIs" => "",
    "Confidently mapped to intergenic regions" => "",
    "Confidently mapped antisense" => "",
    "Sequencing saturation" => "",
    "Valid UMI Sequences" => FRACTION_OF_UMIS_WHICH_ARE_VALID,
    "Reads mapped to TRB" => "",
    "Cells assigned to a sample" => "",
    "Fraction CMO reads usable" => "",
    "Confidently mapped to intronic regions" => INTRONIC_REGION_MAPPING_RATE,
    "Reads confidently mapped to filtered probe set" => "",
    "Valid barcodes" => FRACTION_OF_BARCODES_WHICH_ARE_VALID,
    "Valid GEM barcodes" => FRACTION_OF_BARCODES_WHICH_ARE_VALID,
    "Reads confidently mapped to probe set" => "",
    "Reads mapped to probe set" => "",
    "Fraction unrecognized CMO" => "",
    "Reads split-mapped to probe set" => "",
    "Estimated number of cells" => ESTIMATED_NUMBER_OF_CELLS,
    "Number of reads in the library" => NUMBER_OF_READS,
    "Mean reads per cell-associated barcode" => "",
    "Cells assigned to other samples" => "",
    "Confidently mapped reads in cells" => FRACTION_OF_TRANSCRIPTOMIC_READS_IN_CELLS,
    "Cells with productive V-J spanning (TRA, TRB) pair" => FRACTION_OF_CELLS_WITH_PRODUCTIVE_VJ_SPANNING_PAIR,
    "Valid probe barcodes" => FRACTION_OF_BARCODES_WHICH_ARE_VALID,
    "Mean reads per cell" => MEAN_READS_PER_CELL,
    "Cells with productive TRB contig" => "",
    "Reads mapped to TRA" => "",
};
