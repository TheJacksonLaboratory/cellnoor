use axum::{Json, extract::State};
use cellnoor_types::{
    chromium_dataset::{ChromiumDatasetDetailed, ChromiumDatasetQuery, SavedChromiumDatasetRecord},
    library::SavedLibraryRecord,
    suspension_pool::SavedTaggedSpecimenRecord,
};
use deadpool_postgres::tokio_postgres::Row;

use self::{
    files::{RawFileRecord, chromium_dataset_detailed_links, create_file_tree},
    key_metrics::build_key_metrics,
};
use crate::{
    auth::AuthUser,
    db::{self, DbError, FilterableSqlBuilder},
    handlers::{
        chromium_runs::index_compact::chromium_run_from_record,
        suspension_pools::index_compact::tagged_specimen_from_record,
    },
    state::AppState,
};

mod files;
mod key_metrics;

pub async fn index_chromium_datasets_detailed(
    State(state): State<AppState>,
    user: AuthUser,
    crate::extract::JsonExtractor(query): crate::extract::JsonExtractor<ChromiumDatasetQuery>,
) -> Result<Json<Vec<ChromiumDatasetDetailed>>, DbError> {
    state
        .in_transaction(user, async |tx| {
            select_chromium_datasets_detailed(tx, &query).await
        })
        .await
}

// Visibility required for tests
pub(in super::super) async fn select_chromium_datasets_detailed(
    tx: &db::Transaction<'_>,
    query: &ChromiumDatasetQuery,
) -> Result<Vec<ChromiumDatasetDetailed>, DbError> {
    static SELECT_DETAILED_CHROMIUM_DATASETS: FilterableSqlBuilder =
        FilterableSqlBuilder::new(include_str!("index/select_detailed.sql"));

    Ok(tx
        .select_rows(&SELECT_DETAILED_CHROMIUM_DATASETS, query)
        .await?
        .iter()
        .map(map_detailed_row)
        .collect())
}

fn map_detailed_row(row: &Row) -> ChromiumDatasetDetailed {
    let record: SavedChromiumDatasetRecord = row.get("chromium_dataset");
    let specimens: Vec<SavedTaggedSpecimenRecord> = row.get("specimens");
    let libraries: Vec<SavedLibraryRecord> = row.get("libraries");
    let chromium_run = row.get("chromium_run");

    let mut raw_files: Vec<_> = row.get("raw_files");
    raw_files.sort_by(|p1: &RawFileRecord, p2| p1.path.cmp(&p2.path));

    let parsed_files: Vec<_> = row.get("parsed_files");

    let (key_specimen_metrics, key_library_metrics) = build_key_metrics(
        &specimens,
        &libraries,
        &parsed_files,
        record.pipeline_name.as_ref(),
        record.pipeline_command.as_ref(),
    );

    ChromiumDatasetDetailed {
        links: chromium_dataset_detailed_links(record.id, &raw_files),
        record,
        reference_packages: row.get("reference_packages"),
        predesigned_probe_set: row.get("predesigned_probe_set"),
        custom_probe_set: row.get("custom_probe_set"),
        assay: row.get("assay"),
        libraries,
        specimens: specimens
            .into_iter()
            .map(tagged_specimen_from_record)
            .collect(),
        chromium_run: chromium_run_from_record(chromium_run),
        key_specimen_metrics,
        key_library_metrics,
        files: create_file_tree(&raw_files, parsed_files),
    }
}
