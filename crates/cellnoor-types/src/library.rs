use jiff::Timestamp;
use macro_attributes::base_model;
pub use query::{
    LibraryField, LibraryPredicate, LibraryPredicateInner, LibraryQuery, SimpleLibraryQuery,
};
use uuid::Uuid;

use crate::{
    Relation,
    cdna::creation::LibraryType,
    id::{Id, NoId},
    library::{measurement::LibraryMeasurement, record::LibraryRecord},
    nonempty::{NonemptyString, NonemptyVec},
    nucleic_acid_measurement::NewNucleicAcidMeasurement,
    simple_links::SimpleLinks,
    specimen::Species,
    suspension_pool::TaggedSpecimen,
};

pub mod measurement;
mod query;

mod record {
    use jiff::Timestamp;
    use macro_attributes::select;
    use uuid::Uuid;

    use crate::{cdna::creation::LibraryType, nonempty::NonemptyString, positive::PositiveI32};

    #[cfg(feature = "serde")]
    fn gene_expression() -> LibraryType {
        LibraryType::GeneExpression
    }

    #[select]
    #[cfg_attr(feature = "postgres-types", postgres(name = "library"))]
    pub struct LibraryRecord<T> {
        #[cfg_attr(feature = "serde", serde(flatten))]
        pub id: T,
        pub readable_id: NonemptyString,
        pub cdna_id: Uuid,
        #[cfg_attr(
            feature = "serde",
            serde(rename = "type"),
            serde(skip_deserializing),
            serde(default = "gene_expression")
        )]
        #[cfg_attr(feature = "postgres-types", postgres(name = "type"))]
        pub type_: LibraryType,
        #[cfg_attr(feature = "serde", serde(skip))]
        pub cdna_prepared_at: Timestamp,
        pub single_index_set_name: Option<String>,
        pub dual_index_set_name: Option<String>,
        pub number_of_sample_index_pcr_cycles: PositiveI32,
        pub target_reads_per_cell: Option<PositiveI32>,
        pub prepared_at: Timestamp,
        pub additional_data: Option<serde_json::Value>,
    }
}

impl<T> Relation for LibraryRecord<T> {
    const NAME: &'static str = "library";
}

pub type NewLibraryRecord = LibraryRecord<NoId>;

pub type SavedLibraryRecord = LibraryRecord<Id>;

#[base_model]
pub struct NewLibrary {
    #[cfg_attr(feature = "serde", serde(flatten))]
    pub record: NewLibraryRecord,
    pub measurements: Vec<NewNucleicAcidMeasurement>,
    pub preparers: NonemptyVec<Uuid>,
}

pub type LibraryUpdate = NewLibraryRecord;

#[base_model]
pub struct LibraryCompact {
    #[cfg_attr(feature = "serde", serde(flatten))]
    pub record: SavedLibraryRecord,
    #[cfg_attr(feature = "serde", serde(rename = "type"))]
    pub type_: LibraryType,
    pub links: SimpleLinks,
}

#[base_model]
pub struct LibraryUi {
    pub id: Uuid,
    pub readable_id: NonemptyString,
    pub prepared_at: Timestamp,
    #[cfg_attr(feature = "serde", serde(rename = "type"))]
    pub type_: LibraryType,
    pub species: Species,
    pub project_id: Uuid,
    pub specimen_names: Vec<NonemptyString>,
}

#[base_model]
pub struct LibraryDetailed {
    #[cfg_attr(feature = "serde", serde(flatten))]
    pub library: LibraryCompact,
    pub specimens: Vec<TaggedSpecimen>,
    pub measurements: Vec<LibraryMeasurement>,
    pub preparers: Vec<Uuid>,
}
