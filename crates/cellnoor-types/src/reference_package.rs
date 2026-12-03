use macro_attributes::{base_model, select, sql_enum};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    Relation,
    absolute_url::AbsoluteUrl,
    nonempty::{NonemptyString, NonemptyVec},
};

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "String"))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(with = "String"))]
#[cfg_attr(
    feature = "postgres-types",
    derive(postgres_types::FromSql, postgres_types::ToSql)
)]
#[cfg_attr(feature = "postgres-types", postgres(transparent))]
pub struct AssemblyAccession(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "{accession} is not a versioned GenBank or RefSeq assembly accession like GCA_000001405.28"
)]
pub struct InvalidAssemblyAccession {
    accession: String,
}

impl TryFrom<String> for AssemblyAccession {
    type Error = InvalidAssemblyAccession;

    fn try_from(accession: String) -> Result<Self, Self::Error> {
        let is_number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());

        let is_valid = accession
            .strip_prefix("GCA_")
            .or_else(|| accession.strip_prefix("GCF_"))
            .and_then(|numbers| numbers.split_once('.'))
            .is_some_and(|(number, version)| {
                number.len() == 9 && is_number(number) && is_number(version)
            });

        if !is_valid {
            return Err(InvalidAssemblyAccession { accession });
        }

        Ok(Self(accession))
    }
}

impl AsRef<str> for AssemblyAccession {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[select]
#[cfg_attr(feature = "postgres-types", derive(postgres_types::ToSql))]
#[cfg_attr(feature = "postgres-types", postgres(name = "reference_genome"))]
pub struct ReferenceGenome {
    pub name: NonemptyString,
    pub assembly_name: NonemptyString,
    pub assembly_accession: AssemblyAccession,
    pub annotation_source: NonemptyString,
    pub annotation_release: Option<NonemptyString>,
}

#[sql_enum]
#[cfg_attr(
    feature = "postgres-types",
    postgres(name = "reference_package_provider")
)]
pub enum ReferencePackageProvider {
    TenxGenomics,
    Custom,
}

#[base_model]
#[cfg_attr(
    feature = "serde",
    serde(deny_unknown_fields, tag = "provider", rename_all = "snake_case")
)]
pub enum ReferencePackageProvenance {
    TenxGenomics {
        download_url: AbsoluteUrl,
    },
    Custom {
        build_notes: NonemptyString,
        source_urls: NonemptyVec<AbsoluteUrl>,
    },
}

#[base_model]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct NewReferencePackage {
    pub name: NonemptyString,
    pub reference_json: Value,
    pub genomes: NonemptyVec<ReferenceGenome>,
    pub motifs_url: Option<AbsoluteUrl>,
    pub provenance: ReferencePackageProvenance,
}

impl Relation for NewReferencePackage {
    const NAME: &'static str = "reference_package";
}

#[select]
#[cfg_attr(feature = "postgres-types", postgres(name = "reference_package"))]
pub struct ReferencePackage {
    pub id: Uuid,
    pub name: NonemptyString,
    pub provider: ReferencePackageProvider,
    pub reference_json: Value,
    pub genomes: Vec<ReferenceGenome>,
    pub motifs_url: Option<AbsoluteUrl>,
    pub download_url: Option<AbsoluteUrl>,
    pub build_notes: Option<NonemptyString>,
    pub source_urls: Option<Vec<AbsoluteUrl>>,
}

impl Relation for ReferencePackage {
    const NAME: &'static str = "reference_package";
}

#[cfg(test)]
mod tests {
    use super::AssemblyAccession;

    #[test]
    fn assembly_accession_needs_a_prefix_nine_digits_and_a_version() {
        for accession in ["GCA_000001405.28", "GCF_049354715.1"] {
            AssemblyAccession::try_from(accession.to_owned()).unwrap();
        }

        for accession in [
            "GRCh38.p13",
            "GCA_000001405",
            "GCA_000001405.",
            "GCA_00000140.28",
            "GCB_000001405.28",
            "GCA_000001405.p13",
        ] {
            assert!(
                AssemblyAccession::try_from(accession.to_owned()).is_err(),
                "{accession}"
            );
        }
    }
}
