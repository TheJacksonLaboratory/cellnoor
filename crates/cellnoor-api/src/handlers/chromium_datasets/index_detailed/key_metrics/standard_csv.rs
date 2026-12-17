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
    metric_renaming: &[(&'static str, LibraryType, &'static str)],
) -> impl Iterator<Item = ExtractedMetric<'a>> {
    let specimen_barcode = sample_barcode(row);

    let old_name_to_parsed_row = |(old_name, library_type, renamed_metric)| {
        row.get(old_name).map(|metric_value| ExtractedMetric {
            library_type,
            target: MetricTarget::Specimen {
                barcode: specimen_barcode,
            },
            renamed_metric,
            metric_value,
        })
    };

    metric_renaming
        .iter()
        .copied()
        .filter_map(old_name_to_parsed_row)
}

fn sample_barcode(row: &HashMap<String, TenxCsvValue>) -> &str {
    match row.get("Sample barcodes") {
        Some(TenxCsvValue::String(bc)) if !bc.is_empty() && bc != "---" => bc,
        _ => PSEUDO_BARCODE,
    }
}

type Pipeline = (&'static str, &'static str);

type OldNameLibraryTypeNewName = (&'static str, LibraryType, &'static str);

// We could easily store this in the database, but it's a bit easier to edit and
// sort when it's in application code
static STANDARD_CSV_METRICS_RENAMING: phf::Map<Pipeline, &'static [OldNameLibraryTypeNewName]> = phf::phf_map! {
    ("cellranger", "count") => &[
        ("Estimated Number of Cells", GeneExpression, ESTIMATED_NUMBER_OF_CELLS),
        ("Mean Reads per Cell", GeneExpression, MEAN_READS_PER_CELL),
        ("Median Genes per Cell", GeneExpression, MEDIAN_GENES_PER_CELL),
        // "Number of Reads" counts read pairs, the same as cellranger-arc's "GEX Sequenced read pairs":
        // https://www.10xgenomics.com/support/software/cell-ranger/latest/analysis/outputs/cr-3p-outputs-metrics-count
        // https://www.10xgenomics.com/support/software/cell-ranger-arc/latest/analysis/outputs/metrics
        ("Number of Reads", GeneExpression, SEQUENCED_READ_PAIRS),
        ("Sequencing Saturation", LibraryType::GeneExpression, SEQUENCING_SATURATION),
        ("Reads Mapped Confidently to Genome", LibraryType::GeneExpression, GENOME_MAPPING_RATE),
        ("Reads Mapped Confidently to Intergenic Regions", LibraryType::GeneExpression, INTERGENIC_REGION_MAPPING_RATE),
        ("Reads Mapped Confidently to Intronic Regions", LibraryType::GeneExpression, INTRONIC_REGION_MAPPING_RATE),
        ("Reads Mapped Confidently to Exonic Regions", LibraryType::GeneExpression, EXONIC_REGION_MAPPING_RATE),
        ("Reads Mapped Confidently to Transcriptome", LibraryType::GeneExpression, TRANSCRIPTOME_MAPPING_RATE),
        ("Fraction Reads in Cells", LibraryType::GeneExpression, FRACTION_OF_TRANSCRIPTOMIC_READS_IN_CELLS),
        ("Median UMI Counts per Cell", LibraryType::GeneExpression, MEDIAN_UMI_COUNTS_PER_CELL),
    ],

    // qc_sample_metrics.csv
    ("cellranger", "multi") => &[
        ("GEX: Cells", GeneExpression, ESTIMATED_NUMBER_OF_CELLS),
        ("GEX: Median genes per cell", GeneExpression, MEDIAN_GENES_PER_CELL),
        ("GEX: Median UMI counts per cell", GeneExpression, MEDIAN_UMI_COUNTS_PER_CELL),
        ("GEX: Confidently mapped to genome", GeneExpression, GENOME_MAPPING_RATE),
        ("GEX: Confidently mapped to transcriptome", GeneExpression, TRANSCRIPTOME_MAPPING_RATE),
        ("GEX: Confidently mapped to exonic regions", GeneExpression, EXONIC_REGION_MAPPING_RATE),
        ("GEX: Confidently mapped to intronic regions", GeneExpression, INTRONIC_REGION_MAPPING_RATE),
        ("GEX: Confidently mapped to intergenic regions", GeneExpression, INTERGENIC_REGION_MAPPING_RATE),
        ("GEX: Confidently mapped reads in cells", GeneExpression, FRACTION_OF_TRANSCRIPTOMIC_READS_IN_CELLS),
        ("GEX: Number of reads in cells", GeneExpression, NUMBER_OF_READS_IN_CELLS),
    ],

    ("cellranger-atac", "count") => &[
        ("Estimated number of cells", ChromatinAccessibility, ESTIMATED_NUMBER_OF_CELLS),
        ("Confidently mapped read pairs", ChromatinAccessibility, GENOME_MAPPING_RATE),
        ("Fraction of genome in peaks", ChromatinAccessibility, FRACTION_OF_GENOME_IN_PEAKS),
        ("Fraction of high-quality fragments in cells", ChromatinAccessibility, FRACTION_OF_HIGH_QUALITY_FRAGMENTS_IN_CELLS),
        ("Mean raw read pairs per cell", ChromatinAccessibility, MEAN_READS_PER_CELL),
        ("Median high-quality fragments per cell", ChromatinAccessibility, MEDIAN_HIGH_QUALITY_FRAGMENTS_PER_CELL),
        ("Fraction of transposition events in peaks in cells", ChromatinAccessibility, FRACTION_OF_TRANSPOSITION_EVENTS_IN_PEAKS_IN_CELLS),
        ("Percent duplicates", ChromatinAccessibility, PERCENT_DUPLICATES),
        ("Sequenced read pairs", ChromatinAccessibility, SEQUENCED_READ_PAIRS),
        ("TSS enrichment score", ChromatinAccessibility, TSS_ENRICHMENT_SCORE),
    ],

    ("cellranger-arc", "count") => &[
        ("Estimated number of cells", GeneExpression, ESTIMATED_NUMBER_OF_CELLS),
        ("ATAC Confidently mapped read pairs", ChromatinAccessibility, GENOME_MAPPING_RATE),
        ("ATAC Fraction of genome in peaks", ChromatinAccessibility, FRACTION_OF_GENOME_IN_PEAKS),
        ("ATAC Fraction of high-quality fragments in cells", ChromatinAccessibility, FRACTION_OF_HIGH_QUALITY_FRAGMENTS_IN_CELLS),
        ("ATAC Fraction of transposition events in peaks in cells", ChromatinAccessibility, FRACTION_OF_TRANSPOSITION_EVENTS_IN_PEAKS_IN_CELLS),
        ("ATAC Mean raw read pairs per cell", ChromatinAccessibility, MEAN_READS_PER_CELL),
        ("ATAC Median high-quality fragments per cell", ChromatinAccessibility, MEDIAN_HIGH_QUALITY_FRAGMENTS_PER_CELL),
        ("ATAC Percent duplicates", ChromatinAccessibility, PERCENT_DUPLICATES),
        ("ATAC Sequenced read pairs", ChromatinAccessibility, SEQUENCED_READ_PAIRS),
        ("ATAC TSS enrichment score", ChromatinAccessibility, TSS_ENRICHMENT_SCORE),
        ("GEX Fraction of transcriptomic reads in cells", GeneExpression, FRACTION_OF_TRANSCRIPTOMIC_READS_IN_CELLS),
        ("GEX Mean raw reads per cell", GeneExpression, MEAN_READS_PER_CELL),
        ("GEX Median UMI counts per cell", GeneExpression, MEDIAN_UMI_COUNTS_PER_CELL),
        ("GEX Median genes per cell", GeneExpression, MEDIAN_GENES_PER_CELL),
        // TODO: verify this claude-slop is correct
        // cellranger-arc defines GEX "Percent duplicates" as the fraction of reads originating from an
        // already-observed UMI, which is how cellranger count defines "Sequencing Saturation":
        // https://www.10xgenomics.com/support/software/cell-ranger-arc/latest/analysis/outputs/metrics
        // https://www.10xgenomics.com/support/software/cell-ranger/latest/analysis/outputs/cr-3p-outputs-metrics-count
        ("GEX Percent duplicates", GeneExpression, SEQUENCING_SATURATION),
        ("GEX Reads mapped confidently to exonic regions", GeneExpression, EXONIC_REGION_MAPPING_RATE),
        ("GEX Reads mapped confidently to genome", GeneExpression, GENOME_MAPPING_RATE),
        ("GEX Reads mapped confidently to intergenic regions", GeneExpression, INTERGENIC_REGION_MAPPING_RATE),
        ("GEX Reads mapped confidently to intronic regions", GeneExpression, INTRONIC_REGION_MAPPING_RATE),
        ("GEX Reads mapped confidently to transcriptome", GeneExpression, TRANSCRIPTOME_MAPPING_RATE),
        ("GEX Sequenced read pairs", GeneExpression, SEQUENCED_READ_PAIRS),
    ],
};
