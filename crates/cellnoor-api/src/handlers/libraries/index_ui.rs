use axum::{Json, extract::State};
use cellnoor_types::library::{LibraryQuery, LibraryUi};
use deadpool_postgres::tokio_postgres::Row;

use crate::{
    auth::AuthUser,
    db::{self, DbError, FilterableSqlBuilder},
    state::AppState,
};

pub async fn index_libraries_ui(
    State(state): State<AppState>,
    user: AuthUser,
    crate::extract::JsonExtractor(query): crate::extract::JsonExtractor<LibraryQuery>,
) -> Result<Json<Vec<LibraryUi>>, DbError> {
    state
        .in_transaction(user, async |tx| select_libraries_ui(tx, &query).await)
        .await
}

async fn select_libraries_ui(
    tx: &db::Transaction<'_>,
    query: &LibraryQuery,
) -> Result<Vec<LibraryUi>, DbError> {
    static SELECT_UI_LIBRARIES: FilterableSqlBuilder =
        FilterableSqlBuilder::new(include_str!("index/select_ui.sql"));

    Ok(tx
        .select_rows(&SELECT_UI_LIBRARIES, query)
        .await?
        .iter()
        .map(map_ui_row)
        .collect())
}

fn map_ui_row(row: &Row) -> LibraryUi {
    LibraryUi {
        id: row.get("id"),
        readable_id: row.get("readable_id"),
        prepared_at: row.get("prepared_at"),
        type_: row.get("library_type"),
        species: row.get("species"),
        project_id: row.get("project_id"),
        specimen_names: row.get("specimen_names"),
    }
}

#[cfg(test)]
mod test {
    use cellnoor_types::{
        library::{LibraryPredicateInner, LibraryQuery, LibraryUi},
        operator::UuidOperator,
    };
    use pretty_assertions::assert_eq;

    use crate::{
        handlers::{
            chromium_runs::create::TestChromiumRunKind,
            libraries::{create::insert_test_library, index_ui::select_libraries_ui},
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

        let mut libraries = select_libraries_ui(
            &tx,
            &LibraryQuery::from_filter(
                LibraryPredicateInner::Id(UuidOperator::Eq(*inserted.library.record.id)).into(),
            ),
        )
        .await
        .unwrap();

        let specimen = &inserted.specimens[0].specimen.record;

        let mut specimen_names: Vec<_> = inserted
            .specimens
            .iter()
            .map(|s| s.specimen.record.name.clone())
            .collect();
        specimen_names.sort();
        specimen_names.dedup();

        let expected = LibraryUi {
            id: *inserted.library.record.id,
            readable_id: inserted.library.record.readable_id.clone(),
            prepared_at: inserted.library.record.prepared_at,
            type_: inserted.library.type_,
            species: specimen.species.species,
            project_id: specimen.project_id,
            specimen_names,
        };

        assert_eq!(libraries.len(), 1);
        libraries[0].specimen_names.sort();
        assert_eq!(libraries[0], expected);
    }
}
