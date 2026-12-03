# Reference package fixtures

Each file is a request body for `POST /reference-packages`. This document records where the values in each file come from. All sources were checked on 2026-12-02.

## `reference_json`

The `reference_json` value in every fixture is the unmodified `reference.json` from the top level of the real package directory.

## 10x Genomics packages

### Download URLs

Each `download_url` returned HTTP 200 when checked.

| Fixture | `download_url` |
| --- | --- |
| `refdata-cellranger-arc-GRCh38-2024-A.json` | <https://cf.10xgenomics.com/supp/cell-arc/refdata-cellranger-arc-GRCh38-2024-A.tar.gz> |
| `refdata-cellranger-vdj-GRCh38-alts-ensembl-7.1.0.json` | <https://cf.10xgenomics.com/supp/cell-vdj/refdata-cellranger-vdj-GRCh38-alts-ensembl-7.1.0.tar.gz> |
| `refdata-gex-GRCh38_and_GRCm39-2024-A.json` | <https://cf.10xgenomics.com/supp/cell-exp/refdata-gex-GRCh38_and_GRCm39-2024-A.tar.gz> |

### Assemblies

`reference.json` does not name the assembly. The 10x build scripts name the Ensembl release that each FASTA file was downloaded from. The assembly name and accession are the ones that Ensembl release used.

| Genome | Fixtures | FASTA source | `assembly_name` | `assembly_accession` | Source for the assembly |
| --- | --- | --- | --- | --- | --- |
| `GRCh38` | ARC, two-genome | Ensembl release 109 | `GRCh38.p13` | `GCA_000001405.28` | [Ensembl release 109 species table](https://ftp.ensembl.org/pub/release-109/species_EnsemblVertebrates.txt) |
| `GRCm39` | two-genome | Ensembl release 110 | `GRCm39` | `GCA_000001635.9` | [Ensembl release 110 species table](https://ftp.ensembl.org/pub/release-110/species_EnsemblVertebrates.txt) |
| `vdj_GRCh38_alts_ensembl` | V(D)J | Ensembl release 94 | `GRCh38.p12` | `GCA_000001405.27` | The `#!genome-build` and `#!genome-build-accession` header lines of the [Ensembl release 94 GTF](https://ftp.ensembl.org/pub/release-94/gtf/homo_sapiens/Homo_sapiens.GRCh38.94.chr_patch_hapl_scaff.gtf.gz) |

The FASTA sources for `GRCh38` and `GRCm39` come from the 10x build scripts:

- [Build notes for Cell Ranger reference packages](https://www.10xgenomics.com/support/software/cell-ranger/downloads/cr-ref-build-steps)
- [Build notes for Cell Ranger ARC reference packages](https://www.10xgenomics.com/support/software/cell-ranger-arc/downloads/ref-build-steps)

The FASTA source for `vdj_GRCh38_alts_ensembl` comes from `input_fasta_files` in its `reference.json`, which starts with `release-94/`.

### Annotations

`annotation_source` and `annotation_release` come from `input_gtf_files` in each `reference.json`.

| Genome | `input_gtf_files` entry | `annotation_source` | `annotation_release` |
| --- | --- | --- | --- |
| `GRCh38` | `gencode.v44.primary_assembly.annotation.gtf.filtered` | `GENCODE` | `44` |
| `GRCm39` | `gencode.vM33.primary_assembly.annotation.gtf.filtered` | `GENCODE` | `M33` |
| `vdj_GRCh38_alts_ensembl` | `release-94/gtf/homo_sapiens/Homo_sapiens.GRCh38.94.chr_patch_hapl_scaff.gtf` | `Ensembl` | `94` |

### Motifs

The `motifs_url` in `refdata-cellranger-arc-GRCh38-2024-A.json` is the `motifs_url` in the 10x build script for that package. See the [build notes for Cell Ranger ARC reference packages](https://www.10xgenomics.com/support/software/cell-ranger-arc/downloads/ref-build-steps).

## `calJac240_pri.json`

This package was built in-house from the common marmoset assembly described in [A Complete Genome for the Common Marmoset](https://doi.org/10.64898/2026.03.25.713844), before that paper was published.

| Field | Value | Source |
| --- | --- | --- |
| `assembly_name` | `calJac240_pri` | [NCBI Datasets record for GCA_049354715.1](https://www.ncbi.nlm.nih.gov/datasets/genome/GCA_049354715.1/) |
| `assembly_accession` | `GCA_049354715.1` | `input_fasta_files` in `reference.json` is `GCA_049354715.1_calJac240_pri_chr.fa` |
| `annotation_source` | `CAT` | Column 2 of `genes/genes.gtf.gz` in the package is `CAT` |
| `annotation_release` | none | The annotation was received before publication and has no release |

The `build_notes` text rests on these observations of the package:

- `fasta/genome.fa.fai` lists 24 sequences, named `chr1` to `chr22`, `chrX` and `chrY`. The lengths of `chr1`, `chr2`, `chr3`, `chr22`, `chrX` and `chrY` equal the lengths NCBI reports for GCA_049354715.1.
- NCBI names these sequences `CM111785.1` and so on. The statement that the sequences were renamed is inferred from this difference and from the `_chr` suffix of the FASTA file name. Nobody recorded the renaming step.
- The NCBI record has no mitochondrial sequence, and neither does the package.
- The header of `genes/genes.gtf.gz` says the file was converted from GFF by AGAT.
- The [UCSC description of the CAT gene track](https://hgdownload.soe.ucsc.edu/hubs/GCA/049/354/715/GCA_049354715.1/contrib/T2T-marmoset/html/genes.html) credits the annotation to the authors of the paper.

The `source_urls` are the NCBI Datasets record, the [UCSC Genome Browser page for the assembly](https://genome.ucsc.edu/h/GCA_049354715.1) and the DOI of the paper.
