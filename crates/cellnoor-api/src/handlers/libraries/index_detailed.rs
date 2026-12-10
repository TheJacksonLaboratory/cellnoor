use axum::{Json, extract::State};
use cellnoor_types::{
    library::{LibraryDetailed, LibraryQuery},
    suspension_pool::SavedTaggedSpecimenRecord,
};
use deadpool_postgres::tokio_postgres::Row;

use crate::{
    auth::AuthUser,
    db::{self, DbError, FilterableSqlBuilder},
    handlers::{
        libraries::index_compact::map_compact_row,
        suspension_pools::index_compact::tagged_specimen_from_record,
    },
    state::AppState,
};

pub async fn index_libraries_detailed(
    State(state): State<AppState>,
    user: AuthUser,
    crate::extract::JsonExtractor(query): crate::extract::JsonExtractor<LibraryQuery>,
) -> Result<Json<Vec<LibraryDetailed>>, DbError> {
    state
        .in_transaction(user, async |tx| select_libraries_detailed(tx, &query).await)
        .await
}

// Visibility required for tests
pub(in super::super) async fn select_libraries_detailed(
    tx: &db::Transaction<'_>,
    query: &LibraryQuery,
) -> Result<Vec<LibraryDetailed>, DbError> {
    static SELECT_DETAILED_LIBRARIES: FilterableSqlBuilder =
        FilterableSqlBuilder::new(include_str!("index/select_detailed.sql"));

    Ok(tx
        .select_rows(&SELECT_DETAILED_LIBRARIES, query)
        .await?
        .iter()
        .map(map_detailed_row)
        .collect())
}

fn map_detailed_row(row: &Row) -> LibraryDetailed {
    let specimens: Vec<SavedTaggedSpecimenRecord> = row.get("specimens");

    LibraryDetailed {
        library: map_compact_row(row),
        specimens: specimens
            .into_iter()
            .map(tagged_specimen_from_record)
            .collect(),
        measurements: row.get("measurements"),
        preparers: row.get("preparers"),
    }
}
