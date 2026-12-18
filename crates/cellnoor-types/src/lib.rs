// This is necessary to prevent stupid warnings on the test binary
#![cfg_attr(test, allow(dead_code_pub_in_binary))]
#![allow(uncommon_codepoints)]
#![allow(clippy::derivable_impls)]
pub use relation::Relation;
pub use simple_links::SimpleLinks;

pub mod absolute_url;
pub mod account;
pub mod api_key;
pub mod app_feedback;
pub mod bot_account;
pub mod cdna;
pub mod chromium_dataset;
pub mod chromium_run;
pub mod file_tree;
pub mod id;
pub mod index_set;
pub mod institution;
pub mod library;
pub mod multiplexing_tag;
pub mod nonempty;
pub mod nucleic_acid_measurement;
pub mod permission;
pub mod person;
pub mod positive;
pub mod probe_set;
pub mod project;
pub mod query;
pub mod reference_package;
pub mod relation;
pub(crate) mod simple_links;
pub mod specimen;
pub mod suspension;
pub mod suspension_pool;
pub mod tenx_assay;
pub mod units;

pub mod operator {
    pub use crate::query::filter::{
        ArrayOperator, BoolOperator, F32Operator, I32Operator, I64Operator, JsonOperator,
        SimpleArrayOperator, SimpleJsonOperator, SimpleStringOperator, StringOperator,
        TimestampOperator, UuidOperator,
    };
}

pub mod filter {
    pub use crate::query::filter::Filter;
    #[cfg(feature = "postgres-types")]
    pub use crate::query::filter::{AsPredicate, Predicate, SqlOperator};
}

pub mod order_by {
    pub use crate::query::order_by::{OrderBy, OrderBySet};
}
