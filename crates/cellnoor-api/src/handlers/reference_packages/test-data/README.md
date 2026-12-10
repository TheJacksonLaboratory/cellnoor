# Reference package fixtures

Each file is a request body for `POST /reference-packages`. This document records where the values in each file come from. All sources were checked on 2026-12-02.

## `reference_json`

The `reference_json` value in every fixture is the unmodified `reference.json` from the top level of the real package directory.

## 10x Genomics packages

### Download URLs

Each `download_url` returned HTTP 200 when checked.

| Fixture                                                 | `download_url`                                                                                     |
| ------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| `refdata-cellranger-arc-GRCh38-2024-A.json`             | <https://cf.10xgenomics.com/supp/cell-arc/refdata-cellranger-arc-GRCh38-2024-A.tar.gz>             |
| `refdata-cellranger-vdj-GRCh38-alts-ensembl-7.1.0.json` | <https://cf.10xgenomics.com/supp/cell-vdj/refdata-cellranger-vdj-GRCh38-alts-ensembl-7.1.0.tar.gz> |
| `refdata-gex-GRCh38_and_GRCm39-2024-A.json`             | <https://cf.10xgenomics.com/supp/cell-exp/refdata-gex-GRCh38_and_GRCm39-2024-A.tar.gz>             |

### Assemblies

`reference.json` does not name the assembly. The 10x build scripts name the Ensembl release that each FASTA file was downloaded from. The assembly name and accession are the ones that Ensembl release used.

| Genome                    | Fixtures        | FASTA source        | `assembly_name` | `assembly_accession` | Source for the assembly                                                                                                                                                                                      |
| ------------------------- | --------------- | ------------------- | --------------- | -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `GRCh38`                  | ARC, two-genome | Ensembl release 109 | `GRCh38.p13`    | `GCA_000001405.28`   | [Ensembl release 109 species table](https://ftp.ensembl.org/pub/release-109/species_EnsemblVertebrates.txt)                                                                                                  |
| `GRCm39`                  | two-genome      | Ensembl release 110 | `GRCm39`        | `GCA_000001635.9`    | [Ensembl release 110 species table](https://ftp.ensembl.org/pub/release-110/species_EnsemblVertebrates.txt)                                                                                                  |
| `vdj_GRCh38_alts_ensembl` | V(D)J           | Ensembl release 94  | `GRCh38.p12`    | `GCA_000001405.27`   | The `#!genome-build` and `#!genome-build-accession` header lines of the [Ensembl release 94 GTF](https://ftp.ensembl.org/pub/release-94/gtf/homo_sapiens/Homo_sapiens.GRCh38.94.chr_patch_hapl_scaff.gtf.gz) |

The FASTA sources for `GRCh38` and `GRCm39` come from the 10x build scripts:

- [Build notes for Cell Ranger reference packages](https://www.10xgenomics.com/support/software/cell-ranger/downloads/cr-ref-build-steps)
- [Build notes for Cell Ranger ARC reference packages](https://www.10xgenomics.com/support/software/cell-ranger-arc/downloads/ref-build-steps)

The FASTA source for `vdj_GRCh38_alts_ensembl` comes from `input_fasta_files` in its `reference.json`, which starts with `release-94/`.

### Annotations

`annotation_source` and `annotation_release` come from `input_gtf_files` in each `reference.json`.

| Genome                    | `input_gtf_files` entry                                                       | `annotation_source` | `annotation_release` |
| ------------------------- | ----------------------------------------------------------------------------- | ------------------- | -------------------- |
| `GRCh38`                  | `gencode.v44.primary_assembly.annotation.gtf.filtered`                        | `GENCODE`           | `44`                 |
| `GRCm39`                  | `gencode.vM33.primary_assembly.annotation.gtf.filtered`                       | `GENCODE`           | `M33`                |
| `vdj_GRCh38_alts_ensembl` | `release-94/gtf/homo_sapiens/Homo_sapiens.GRCh38.94.chr_patch_hapl_scaff.gtf` | `Ensembl`           | `94`                 |

### Motifs

The `motifs_url` in `refdata-cellranger-arc-GRCh38-2024-A.json` is the `motifs_url` in the 10x build script for that package. See the [build notes for Cell Ranger ARC reference packages](https://www.10xgenomics.com/support/software/cell-ranger-arc/downloads/ref-build-steps).
