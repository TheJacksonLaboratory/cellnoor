use std::collections::HashMap;

use csvranger::TenxCsvValue;
use indexmap::IndexMap;
use jiff::Timestamp;
use macro_attributes::{base_model, select, unit_enum};
#[cfg(all(feature = "postgres-types", feature = "schemars"))]
use postgres_types::Json;
pub use query::{
    ChromiumDatasetField, ChromiumDatasetPredicate, ChromiumDatasetPredicateInner,
    ChromiumDatasetQuery, SimpleChromiumDatasetQuery,
};
use uuid::Uuid;

use crate::{
    Relation,
    cdna::creation::LibraryType,
    chromium_dataset::record::ChromiumDatasetRecord,
    chromium_run::ChromiumRunCompact,
    file_tree::FileTreeNode,
    id::{Id, NoId},
    library::SavedLibraryRecord,
    nonempty::{NonemptyString, NonemptyVec},
    probe_set::{CustomProbeSetHeader, PredesignedProbeSetHeader},
    reference_package::ReferencePackage,
    simple_links::SimpleLinks,
    specimen::Species,
    suspension_pool::TaggedSpecimen,
    tenx_assay::{SampleMultiplexing, TenxAssay},
};

mod query;

mod record {
    use jiff::Timestamp;
    use macro_attributes::select;

    use crate::nonempty::NonemptyString;

    #[select]
    #[cfg_attr(feature = "postgres-types", postgres(name = "chromium_dataset"))]
    pub struct ChromiumDatasetRecord<T> {
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub id: T,
        pub name: NonemptyString,
        pub delivered_at: Timestamp,
        pub pipeline_name: NonemptyString,
        pub pipeline_command: NonemptyString,
        pub pipeline_version: NonemptyString,
        pub predesigned_probe_set_name: Option<NonemptyString>,
        pub custom_probe_set_name: Option<NonemptyString>,
        pub additional_data: Option<serde_json::Value>,
    }
}

impl<T> Relation for ChromiumDatasetRecord<T> {
    const NAME: &'static str = "chromium_dataset";
}

pub type NewChromiumDatasetRecord = ChromiumDatasetRecord<NoId>;

pub type SavedChromiumDatasetRecord = ChromiumDatasetRecord<Id>;

pub type ChromiumDatasetUpdate = NewChromiumDatasetRecord;

#[base_model]
pub struct NewChromiumDataset {
    #[cfg_attr(feature = "serde", serde(flatten))]
    pub record: NewChromiumDatasetRecord,
    pub library_ids: NonemptyVec<Uuid>,
    pub reference_package_names: Vec<NonemptyString>,
}

#[base_model]
pub struct ChromiumDatasetCompact {
    #[cfg_attr(feature = "serde", serde(flatten))]
    pub record: SavedChromiumDatasetRecord,
    pub links: SimpleLinks,
}

#[base_model]
pub struct ChromiumDatasetUi {
    pub id: Uuid,
    pub name: NonemptyString,
    pub delivered_at: Timestamp,
    pub assay_name: NonemptyString,
    pub assay_sample_multiplexing: Option<SampleMultiplexing>,
    pub species: Species,
    pub project_id: Uuid,
    pub specimen_names: Vec<NonemptyString>,
    pub specimen_tissues: Vec<NonemptyString>,
}

#[base_model]
pub struct ChromiumDatasetDetailedLinks {
    #[cfg_attr(feature = "serde", serde(flatten))]
    pub simple: SimpleLinks,
    pub file_dir: String,
    pub raw_files: Vec<String>,
}

#[unit_enum]
pub enum MetricGroupType {
    #[cfg_attr(feature = "serde", serde(rename = "Physical library ID"))]
    PhysicalLibraryId,
    #[cfg_attr(feature = "serde", serde(rename = "CMO Name"))]
    CmoName,
    #[cfg_attr(feature = "serde", serde(rename = "OCM Barcode ID"))]
    OcmBarcodeId,
    #[cfg_attr(feature = "serde", serde(rename = "Probe barcode ID"))]
    ProbeBarcodeId,
    #[cfg_attr(feature = "serde", serde(rename = "Fastq ID"))]
    FastqId,
}

#[base_model]
pub struct TransposedCsvRow {
    #[cfg_attr(
        feature = "serde",
        serde(rename = "Category", alias = "Library or Sample")
    )]
    pub category: String,
    #[cfg_attr(feature = "serde", serde(rename = "Library Type"))]
    pub library_type: LibraryType,
    #[cfg_attr(feature = "serde", serde(rename = "Grouped By"))]
    pub grouped_by: Option<MetricGroupType>,
    #[cfg_attr(feature = "serde", serde(rename = "Group Name"))]
    pub group_name: String,
    #[cfg_attr(feature = "serde", serde(rename = "Metric Name"))]
    pub metric_name: String,
    #[cfg_attr(feature = "serde", serde(rename = "Metric Value"))]
    pub metric_value: TenxCsvValue,
}

#[base_model]
#[cfg_attr(feature = "serde", serde(tag = "format", rename_all = "snake_case"))]
pub enum ChromiumDatasetParsedFileData {
    StandardCsv {
        // We have to store the column order because postgres JSONB columns
        // don't preserve key order
        columns: Vec<String>,
        data: Vec<HashMap<String, TenxCsvValue>>,
    },
    TransposedCsv {
        data: Vec<TransposedCsvRow>,
    },
    Json {
        data: HashMap<String, serde_json::Value>,
    },
}

#[select]
#[cfg_attr(
    feature = "postgres-types",
    postgres(name = "chromium_dataset_parsed_file")
)]
pub struct ChromiumDatasetParsedFileRecord {
    pub dataset_id: Uuid,
    pub path: NonemptyString,
    #[cfg(feature = "postgres-types")]
    #[cfg_attr(feature = "schemars", schemars(with = "ChromiumDatasetParsedFileData"))]
    pub data: Json<ChromiumDatasetParsedFileData>,
    #[cfg(not(feature = "postgres-types"))]
    pub data: ChromiumDatasetParsedFileData,
}

// We can't use base_model for these because you can't deserialize a &'static
// str
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct KeySpecimenMetrics {
    pub specimen_id: Uuid,
    pub specimen_readable_id: NonemptyString,
    pub specimen_name: NonemptyString,
    // IndexMap so that order is maintained when serializing
    pub renamed_metrics: IndexMap<&'static str, TenxCsvValue>,
}

// We can't use base_model for these because you can't deserialize a &'static
// str
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct KeyLibraryMetrics {
    pub library_id: Uuid,
    pub library_readable_id: NonemptyString,
    // IndexMap so that order is maintained when serializing
    pub renamed_metrics: IndexMap<&'static str, TenxCsvValue>,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ChromiumDatasetDetailed {
    #[cfg_attr(feature = "serde", serde(flatten))]
    pub record: SavedChromiumDatasetRecord,
    pub reference_packages: Vec<ReferencePackage>,
    pub predesigned_probe_set: Option<PredesignedProbeSetHeader>,
    pub custom_probe_set: Option<CustomProbeSetHeader>,
    pub assay: TenxAssay,
    pub chromium_run: ChromiumRunCompact,
    pub links: ChromiumDatasetDetailedLinks,
    pub libraries: Vec<SavedLibraryRecord>,
    pub specimens: Vec<TaggedSpecimen>,
    // IndexMap so that order is maintained when serializing
    pub key_specimen_metrics: IndexMap<LibraryType, Vec<KeySpecimenMetrics>>,
    pub key_library_metrics: IndexMap<LibraryType, Vec<KeyLibraryMetrics>>,
    pub files: Vec<FileTreeNode<ChromiumDatasetParsedFileData>>,
}
