use std::collections::HashMap;

use LibraryType::{ChromatinAccessibility, GeneExpression};
use cellnoor_types::cdna::creation::LibraryType;
use csvranger::TenxCsvValue;

use super::{ExtractedMetric, MetricTarget, PSEUDO_BARCODE, renamed_metrics::*};

pub(super) fn extract_key_metrics_from_standard_csv<'a>(
    csv: &'a [HashMap<String, TenxCsvValue>],
    pipeline: &str,
    pipeline_command: &str,
) -> Option<impl Iterator<Item = ExtractedMetric<'a>>> {
    let metric_renaming = STANDARD_CSV_METRICS_RENAMING.get(&(pipeline, pipeline_command))?;

    let processed = csv
        .iter()
        .flat_map(|row| extract_metrics_from_row(row, metric_renaming));

    Some(processed)
}

fn extract_metrics_from_row<'a>(
    row: &'a HashMap<String, TenxCsvValue>,
    metric_renaming: &[MetricSpec],
) -> impl Iterator<Item = ExtractedMetric<'a>> {
    let barcode = specimen_barcode(row);

    // We iterate over the metric-renaming rather than the keys of the row
    // because the former has an order we like
    metric_renaming
        .iter()
        .copied()
        .filter_map(|spec| extract_metric_from_row(row, barcode, spec))
}

fn extract_metric_from_row<'a>(
    row: &'a HashMap<String, TenxCsvValue>,
    barcode: &'a str,
    MetricSpec {
        old_name,
        library_type,
        type_: metric_type,
        new_name,
    }: MetricSpec,
) -> Option<ExtractedMetric<'a>> {
    let target = match metric_type {
        MetricType::Library => MetricTarget::Library,
        MetricType::Specimen => MetricTarget::Specimen { barcode },
    };

    row.get(old_name).map(|metric_value| ExtractedMetric {
        library_type,
        target,
        renamed_metric: new_name,
        metric_value,
    })
}

fn specimen_barcode(row: &HashMap<String, TenxCsvValue>) -> &str {
    match row.get("Sample barcodes") {
        Some(TenxCsvValue::String(bc)) if !bc.is_empty() && bc != "---" => bc,
        _ => PSEUDO_BARCODE,
    }
}

type Pipeline = (&'static str, &'static str);

#[derive(Debug, Clone, Copy)]
struct MetricSpec {
    old_name: &'static str,
    library_type: LibraryType,
    type_: MetricType,
    new_name: &'static str,
}

#[derive(Debug, Clone, Copy)]
enum MetricType {
    Library,
    Specimen,
}

// We could easily store this in the database, but it's a bit easier to edit and
// sort when it's in application code
static STANDARD_CSV_METRICS_RENAMING: phf::Map<Pipeline, &'static [MetricSpec]> = phf::phf_map! {
    ("cellranger", "count") => &[
        MetricSpec{old_name: "Estimated Number of Cells", library_type: GeneExpression, type_: MetricType::Specimen, new_name: ESTIMATED_NUMBER_OF_CELLS},
        MetricSpec{old_name: "Mean Reads per Cell", library_type: GeneExpression, type_: MetricType::Library, new_name: MEAN_READS_PER_CELL},
        MetricSpec{old_name: "Median Genes per Cell", library_type: GeneExpression, type_: MetricType::Specimen, new_name: MEDIAN_GENES_PER_CELL},
        // Number of Reads counts read pairs, the same as cellranger-arc's GEX Sequenced read pairs:
        // https://www.10xgenomics.com/support/software/cell-ranger/latest/analysis/outputs/cr-3p-outputs-metrics-count
        // https://www.10xgenomics.com/support/software/cell-ranger-arc/latest/analysis/outputs/metrics
        MetricSpec{old_name: "Number of Reads", library_type: GeneExpression, type_: MetricType::Library, new_name: SEQUENCED_READ_PAIRS},
        MetricSpec{old_name: "Valid Barcodes", library_type: GeneExpression, type_: MetricType::Library, new_name: FRACTION_OF_BARCODES_WHICH_ARE_VALID},
        // Valid UMIs and Valid UMI Sequences are two names for the same metric, used by different Cell Ranger versions
        MetricSpec{old_name: "Valid UMIs", library_type: GeneExpression, type_: MetricType::Library, new_name: FRACTION_OF_UMIS_WHICH_ARE_VALID},
        MetricSpec{old_name: "Valid UMI Sequences", library_type: GeneExpression, type_: MetricType::Library, new_name: FRACTION_OF_UMIS_WHICH_ARE_VALID},
        MetricSpec{old_name: "Sequencing Saturation", library_type: GeneExpression, type_: MetricType::Library, new_name: SEQUENCING_SATURATION},
        MetricSpec{old_name: "Reads Mapped Confidently to Genome", library_type: LibraryType::GeneExpression, type_: MetricType::Library, new_name: GENOME_MAPPING_RATE},
        MetricSpec{old_name: "Reads Mapped Confidently to Intergenic Regions", library_type: GeneExpression, type_: MetricType::Library, new_name: INTERGENIC_REGION_MAPPING_RATE},
        MetricSpec{old_name: "Reads Mapped Confidently to Intronic Regions", library_type: GeneExpression, type_: MetricType::Library, new_name: INTRONIC_REGION_MAPPING_RATE},
        MetricSpec{old_name: "Reads Mapped Confidently to Exonic Regions", library_type: GeneExpression, type_: MetricType::Library, new_name: EXONIC_REGION_MAPPING_RATE},
        MetricSpec{old_name: "Reads Mapped Confidently to Transcriptome", library_type: GeneExpression, type_: MetricType::Library, new_name: TRANSCRIPTOME_MAPPING_RATE},
        MetricSpec{old_name: "Reads Mapped Antisense to Gene", library_type: GeneExpression, type_: MetricType::Library, new_name: ANTISENSE_MAPPING_RATE},
        MetricSpec{old_name: "Fraction Reads in Cells", library_type: GeneExpression, type_: MetricType::Library, new_name: FRACTION_OF_TRANSCRIPTOMIC_READS_IN_CELLS},
        MetricSpec{old_name: "Total Genes Detected", library_type: GeneExpression, type_: MetricType::Specimen, new_name: TOTAL_GENES_DETECTED},
        MetricSpec{old_name: "Median UMI Counts per Cell", library_type: GeneExpression, type_: MetricType::Specimen, new_name: MEDIAN_UMI_COUNTS_PER_CELL},
    ],

    // qc_sample_metrics.csv
    ("cellranger", "multi") => &[
        MetricSpec{old_name: "GEX: Cells", library_type: GeneExpression, type_: MetricType::Specimen, new_name: ESTIMATED_NUMBER_OF_CELLS},
        MetricSpec{old_name: "GEX: Median genes per cell", library_type: GeneExpression, type_: MetricType::Specimen, new_name: MEDIAN_GENES_PER_CELL},
        MetricSpec{old_name: "GEX: Median UMI counts per cell", library_type: GeneExpression, type_: MetricType::Specimen, new_name: MEDIAN_UMI_COUNTS_PER_CELL},
        MetricSpec{old_name: "GEX: Total genes detected", library_type: GeneExpression, type_: MetricType::Specimen, new_name: TOTAL_GENES_DETECTED},
        MetricSpec{old_name: "GEX: Confidently mapped to genome", library_type: GeneExpression, type_: MetricType::Specimen, new_name: GENOME_MAPPING_RATE},
        MetricSpec{old_name: "GEX: Confidently mapped to transcriptome", library_type: GeneExpression, type_: MetricType::Specimen, new_name: TRANSCRIPTOME_MAPPING_RATE},
        MetricSpec{old_name: "GEX: Confidently mapped to exonic regions", library_type: GeneExpression, type_: MetricType::Specimen, new_name: EXONIC_REGION_MAPPING_RATE},
        MetricSpec{old_name: "GEX: Confidently mapped to intronic regions", library_type: GeneExpression, type_: MetricType::Specimen, new_name: INTRONIC_REGION_MAPPING_RATE},
        MetricSpec{old_name: "GEX: Confidently mapped to intergenic regions", library_type: GeneExpression, type_: MetricType::Specimen, new_name: INTERGENIC_REGION_MAPPING_RATE},
        MetricSpec{old_name: "GEX: Confidently mapped antisense", library_type: GeneExpression, type_: MetricType::Specimen, new_name: ANTISENSE_MAPPING_RATE},
        MetricSpec{old_name: "GEX: Reads confidently mapped to filtered probe set", library_type: GeneExpression, type_: MetricType::Specimen, new_name: FRACTION_OF_READS_MAPPED_TO_FILTERED_PROBE_SET},
        MetricSpec{old_name: "GEX: Reads half-mapped to probe set", library_type: GeneExpression, type_: MetricType::Specimen, new_name: FRACTION_OF_READS_HALF_MAPPED_TO_PROBE_SET},
        MetricSpec{old_name: "GEX: Reads split-mapped to probe set", library_type: GeneExpression, type_: MetricType::Specimen, new_name: FRACTION_OF_READS_SPLIT_MAPPED_TO_PROBE_SET},
        MetricSpec{old_name: "GEX: Confidently mapped reads in cells", library_type: GeneExpression, type_: MetricType::Specimen, new_name: FRACTION_OF_TRANSCRIPTOMIC_READS_IN_CELLS},
        MetricSpec{old_name: "GEX: Number of reads in cells", library_type: GeneExpression, type_: MetricType::Specimen, new_name: NUMBER_OF_READS_IN_CELLS},
        MetricSpec{old_name: "GEX: Estimated UMIs from genomic DNA", library_type: GeneExpression, type_: MetricType::Specimen, new_name: FRACTION_OF_UMIS_FROM_GENOMIC_DNA},
    ],

    ("cellranger-atac", "count") => &[
        MetricSpec{old_name: "Estimated number of cells", library_type: ChromatinAccessibility, type_: MetricType::Specimen, new_name: ESTIMATED_NUMBER_OF_CELLS},
        MetricSpec{old_name: "Confidently mapped read pairs", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: GENOME_MAPPING_RATE},
        MetricSpec{old_name: "Estimated bulk library complexity", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: BULK_LIBRARY_COMPLEXITY},
        MetricSpec{old_name: "Fraction of genome in peaks", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_GENOME_IN_PEAKS},
        MetricSpec{old_name: "Fraction of high-quality fragments in cells", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_HIGH_QUALITY_FRAGMENTS_IN_CELLS},
        MetricSpec{old_name: "Fraction of high-quality fragments overlapping TSS", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_FRAGMENTS_OVERLAPPING_TSS},
        MetricSpec{old_name: "Fraction of high-quality fragments overlapping peaks", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_FRAGMENTS_OVERLAPPING_PEAKS},
        MetricSpec{old_name: "Mean raw read pairs per cell", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: MEAN_READS_PER_CELL},
        MetricSpec{old_name: "Median high-quality fragments per cell", library_type: ChromatinAccessibility, type_: MetricType::Specimen, new_name: MEDIAN_HIGH_QUALITY_FRAGMENTS_PER_CELL},
        MetricSpec{old_name: "Fraction of transposition events in peaks in cells", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_TRANSPOSITION_EVENTS_IN_PEAKS_IN_CELLS},
        MetricSpec{old_name: "Percent duplicates", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: PERCENT_DUPLICATES},
        MetricSpec{old_name: "Sequenced read pairs", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: SEQUENCED_READ_PAIRS},
        MetricSpec{old_name: "TSS enrichment score", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: TSS_ENRICHMENT_SCORE},
        MetricSpec{old_name: "Valid barcodes", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_BARCODES_WHICH_ARE_VALID},
    ],

    ("cellranger-arc", "count") => &[
        MetricSpec{old_name: "Estimated number of cells", library_type: GeneExpression, type_: MetricType::Specimen, new_name: ESTIMATED_NUMBER_OF_CELLS},
        MetricSpec{old_name: "ATAC Confidently mapped read pairs", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: GENOME_MAPPING_RATE},
        MetricSpec{old_name: "ATAC Fraction of genome in peaks", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_GENOME_IN_PEAKS},
        MetricSpec{old_name: "ATAC Fraction of high-quality fragments in cells", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_HIGH_QUALITY_FRAGMENTS_IN_CELLS},
        MetricSpec{old_name: "ATAC Fraction of high-quality fragments overlapping TSS", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_FRAGMENTS_OVERLAPPING_TSS},
        MetricSpec{old_name: "ATAC Fraction of high-quality fragments overlapping peaks", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_FRAGMENTS_OVERLAPPING_PEAKS},
        MetricSpec{old_name: "ATAC Fraction of transposition events in peaks in cells", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_TRANSPOSITION_EVENTS_IN_PEAKS_IN_CELLS},
        MetricSpec{old_name: "ATAC Mean raw read pairs per cell", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: MEAN_READS_PER_CELL},
        MetricSpec{old_name: "ATAC Median high-quality fragments per cell", library_type: ChromatinAccessibility, type_: MetricType::Specimen, new_name: MEDIAN_HIGH_QUALITY_FRAGMENTS_PER_CELL},
        MetricSpec{old_name: "ATAC Percent duplicates", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: PERCENT_DUPLICATES},
        MetricSpec{old_name: "ATAC Sequenced read pairs", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: SEQUENCED_READ_PAIRS},
        MetricSpec{old_name: "ATAC TSS enrichment score", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: TSS_ENRICHMENT_SCORE},
        MetricSpec{old_name: "ATAC Valid barcodes", library_type: ChromatinAccessibility, type_: MetricType::Library, new_name: FRACTION_OF_BARCODES_WHICH_ARE_VALID},
        MetricSpec{old_name: "GEX Fraction of transcriptomic reads in cells", library_type: GeneExpression, type_: MetricType::Library, new_name: FRACTION_OF_TRANSCRIPTOMIC_READS_IN_CELLS},
        MetricSpec{old_name: "GEX Mean raw reads per cell", library_type: GeneExpression, type_: MetricType::Library, new_name: MEAN_READS_PER_CELL},
        MetricSpec{old_name: "GEX Median UMI counts per cell", library_type: GeneExpression, type_: MetricType::Specimen, new_name: MEDIAN_UMI_COUNTS_PER_CELL},
        MetricSpec{old_name: "GEX Median genes per cell", library_type: GeneExpression, type_: MetricType::Specimen, new_name: MEDIAN_GENES_PER_CELL},
        // TODO: verify this claude-slop is correct
        // cellranger-arc defines GEX Percent duplicates as the fraction of reads originating from an
        // already-observed UMI, which is how cellranger count defines Sequencing Saturation:
        // https://www.10xgenomics.com/support/software/cell-ranger-arc/latest/analysis/outputs/metrics
        // https://www.10xgenomics.com/support/software/cell-ranger/latest/analysis/outputs/cr-3p-outputs-metrics-count
        MetricSpec{old_name: "GEX Percent duplicates", library_type: GeneExpression, type_: MetricType::Library, new_name: SEQUENCING_SATURATION},
        MetricSpec{old_name: "GEX Reads mapped antisense to gene", library_type: GeneExpression, type_: MetricType::Library, new_name: ANTISENSE_MAPPING_RATE},
        MetricSpec{old_name: "GEX Reads mapped confidently to exonic regions", library_type: GeneExpression, type_: MetricType::Library, new_name: EXONIC_REGION_MAPPING_RATE},
        MetricSpec{old_name: "GEX Reads mapped confidently to genome", library_type: GeneExpression, type_: MetricType::Library, new_name: GENOME_MAPPING_RATE},
        MetricSpec{old_name: "GEX Reads mapped confidently to intergenic regions", library_type: GeneExpression, type_: MetricType::Library, new_name: INTERGENIC_REGION_MAPPING_RATE},
        MetricSpec{old_name: "GEX Reads mapped confidently to intronic regions", library_type: GeneExpression, type_: MetricType::Library, new_name: INTRONIC_REGION_MAPPING_RATE},
        MetricSpec{old_name: "GEX Reads mapped confidently to transcriptome", library_type: GeneExpression, type_: MetricType::Library, new_name: TRANSCRIPTOME_MAPPING_RATE},
        MetricSpec{old_name: "GEX Sequenced read pairs", library_type: GeneExpression, type_: MetricType::Library, new_name: SEQUENCED_READ_PAIRS},
        MetricSpec{old_name: "GEX Total genes detected", library_type: GeneExpression, type_: MetricType::Specimen, new_name: TOTAL_GENES_DETECTED},
        MetricSpec{old_name: "GEX Valid UMIs", library_type: GeneExpression, type_: MetricType::Library, new_name: FRACTION_OF_UMIS_WHICH_ARE_VALID},
        MetricSpec{old_name: "GEX Valid barcodes", library_type: GeneExpression, type_: MetricType::Library, new_name: FRACTION_OF_BARCODES_WHICH_ARE_VALID},
    ],
};

// These are intentionally skipped but left as comments to document what we
// don't care about
//
// cellranger count
// - Q30 Bases in Barcode
// - Q30 Bases in RNA Read
// - Q30 Bases in UMI
// - Reads Mapped to Genome
//
// cellranger multi (qc_sample_metrics.csv)
// - GEX: Estimated UMIs from genomic DNA per unspliced probe
// - GEX: Mapped to genome
// - GEX: Reads confidently mapped to probe set
// - GEX: Reads mapped to probe set
//
// cellranger-atac count
// - Fraction of all fragments in cells
// - Fraction of all fragments that pass all filters and overlap called peaks
// - Fragments flanking a single nucleosome
// - Fragments in nucleosome-free regions
// - Non-nuclear read pairs
// - Number of peaks
// - Q30 bases in barcode
// - Q30 bases in read 1
// - Q30 bases in read 2
// - Q30 bases in sample index i1
// - Sequencing saturation
// - Unmapped read pairs
//
// cellranger-arc count
// - ATAC Non-nuclear read pairs
// - ATAC Number of peaks
// - ATAC Q30 bases in barcode
// - ATAC Q30 bases in read 1
// - ATAC Q30 bases in read 2
// - ATAC Q30 bases in sample index i1
// - ATAC Unmapped read pairs
// - Feature linkages detected
// - GEX Q30 bases in UMI
// - GEX Q30 bases in barcode
// - GEX Q30 bases in read 2
// - GEX Reads mapped to genome
// - GEX Reads with TSO
// - Linked genes
// - Linked peaks
