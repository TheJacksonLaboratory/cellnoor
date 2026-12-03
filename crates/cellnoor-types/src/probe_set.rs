use macro_attributes::select;
use uuid::Uuid;

use crate::{Relation, absolute_url::AbsoluteUrl, nonempty::NonemptyString};

#[select]
#[cfg_attr(feature = "postgres-types", postgres(name = "probe_set"))]
pub struct ProbeSet {
    pub id: Uuid,
    pub panel_name: NonemptyString,
    pub panel_type: NonemptyString,
    pub reference_genome: NonemptyString,
    pub reference_version: Option<NonemptyString>,
    pub file_format: NonemptyString,
    pub download_url: Option<AbsoluteUrl>,
    pub build_notes: Option<NonemptyString>,
}

impl Relation for ProbeSet {
    const NAME: &'static str = "probe_set";
}
