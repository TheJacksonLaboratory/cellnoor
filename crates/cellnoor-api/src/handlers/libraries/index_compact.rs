use axum::{Json, extract::State};
use cellnoor_types::{
    SimpleLinks,
    library::{LibraryCompact, LibraryQuery, SavedLibraryRecord},
};
use deadpool_postgres::tokio_postgres::Row;

use crate::{
    auth::AuthUser,
    db::{self, DbError, FilterableSqlBuilder},
    state::AppState,
};

pub async fn index_libraries(
    State(state): State<AppState>,
    user: AuthUser,
    crate::extract::JsonExtractor(query): crate::extract::JsonExtractor<LibraryQuery>,
) -> Result<Json<Vec<LibraryCompact>>, DbError> {
    state
        .in_transaction(user, async |tx| select_libraries_compact(tx, &query).await)
        .await
}

async fn select_libraries_compact(
    tx: &db::Transaction<'_>,
    query: &LibraryQuery,
) -> Result<Vec<LibraryCompact>, DbError> {
    static SELECT_COMPACT_LIBRARIES: FilterableSqlBuilder =
        FilterableSqlBuilder::new(include_str!("index/select_compact.sql"));

    Ok(tx
        .select_rows(&SELECT_COMPACT_LIBRARIES, query)
        .await?
        .iter()
        .map(map_compact_row)
        .collect())
}

pub(super) fn map_compact_row(row: &Row) -> LibraryCompact {
    let record: SavedLibraryRecord = row.get("library");
    let type_ = row.get("library_type");

    LibraryCompact {
        links: SimpleLinks::from_str_and_id("/libraries", record.id),
        record,
        type_,
    }
}

#[cfg(test)]
mod test {
    use cellnoor_types::{
        library::{LibraryField, LibraryPredicateInner, LibraryQuery},
        operator::UuidOperator,
        specimen::SpecimenField,
    };
    use pretty_assertions::assert_eq;

    use crate::{
        db::test_utils::ensure_fields_are_selectable,
        handlers::{
            chromium_runs::create::TestChromiumRunKind,
            libraries::{create::insert_test_library, index_compact::select_libraries_compact},
        },
        state::dev_util::db_client_as_admin,
    };

    #[tokio::test(flavor = "multi_thread")]
    async fn select_with_filter() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let (_, inserted) = insert_test_library(&tx, TestChromiumRunKind::Standard, |_| ())
            .await
            .unwrap();

        let libraries = select_libraries_compact(
            &tx,
            &LibraryQuery::from_filter(
                LibraryPredicateInner::Id(UuidOperator::Eq(*inserted.library.record.id)).into(),
            ),
        )
        .await
        .unwrap();

        assert_eq!(libraries.len(), 1);
        assert_eq!(libraries[0].record, inserted.library.record);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn select_fields() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let view = "chromium_library_to_specimen";

        tokio::join!(
            ensure_fields_are_selectable::<SpecimenField>(&tx, view),
            ensure_fields_are_selectable::<LibraryField>(&tx, view),
        );
    }
}
