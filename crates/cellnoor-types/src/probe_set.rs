use macro_attributes::{base_model, select, sql_enum};

use crate::{Relation, absolute_url::TenxGenomicsUrl, nonempty::NonemptyString};

#[sql_enum]
#[derive(strum::EnumString)]
#[strum(serialize_all = "snake_case", ascii_case_insensitive)]
#[cfg_attr(
    feature = "postgres-types",
    postgres(name = "probe_set_panel_type", allow_mismatch)
)]
pub enum PredesignedPanelType {
    Predesigned,
}

#[sql_enum]
#[derive(strum::EnumString)]
#[strum(serialize_all = "snake_case", ascii_case_insensitive)]
#[cfg_attr(
    feature = "postgres-types",
    postgres(name = "probe_set_panel_type", allow_mismatch)
)]
pub enum CustomPanelType {
    Custom,
}

#[select]
#[cfg_attr(feature = "postgres-types", derive(postgres_types::ToSql))]
#[cfg_attr(feature = "postgres-types", postgres(name = "probe_set_header"))]
#[cfg_attr(feature = "schemars", schemars(rename = "{P}ProbeSetHeader"))]
pub struct ProbeSetHeader<P> {
    pub panel_name: NonemptyString,
    pub panel_type: P,
    pub reference_genome: NonemptyString,
    pub reference_version: NonemptyString,
    pub file_format: NonemptyString,
}

pub type PredesignedProbeSetHeader = ProbeSetHeader<PredesignedPanelType>;

pub type CustomProbeSetHeader = ProbeSetHeader<CustomPanelType>;

#[base_model]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct NewPredesignedProbeSet {
    pub download_url: TenxGenomicsUrl,
}

#[select]
#[cfg_attr(feature = "postgres-types", postgres(name = "predesigned_probe_set"))]
pub struct PredesignedProbeSet {
    pub name: NonemptyString,
    pub header: PredesignedProbeSetHeader,
    pub download_url: TenxGenomicsUrl,
}

impl Relation for PredesignedProbeSet {
    const NAME: &'static str = "predesigned_probe_set";
}

#[select]
#[cfg_attr(feature = "postgres-types", postgres(name = "custom_probe_set"))]
pub struct CustomProbeSet {
    pub name: NonemptyString,
    pub header: CustomProbeSetHeader,
    pub contents: String,
}

impl Relation for CustomProbeSet {
    const NAME: &'static str = "custom_probe_set";
}
