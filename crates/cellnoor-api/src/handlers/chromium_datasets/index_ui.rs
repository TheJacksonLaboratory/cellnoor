use axum::{Json, extract::State};
use cellnoor_types::chromium_dataset::{ChromiumDatasetQuery, ChromiumDatasetUi};
use deadpool_postgres::tokio_postgres::Row;

use crate::{
    auth::AuthUser,
    db::{self, DbError, FilterableSqlBuilder},
    state::AppState,
};

pub async fn index_chromium_datasets_ui(
    State(state): State<AppState>,
    user: AuthUser,
    crate::extract::JsonExtractor(query): crate::extract::JsonExtractor<ChromiumDatasetQuery>,
) -> Result<Json<Vec<ChromiumDatasetUi>>, DbError> {
    state
        .in_transaction(user, async |tx| {
            select_chromium_datasets_ui(tx, &query).await
        })
        .await
}

async fn select_chromium_datasets_ui(
    tx: &db::Transaction<'_>,
    query: &ChromiumDatasetQuery,
) -> Result<Vec<ChromiumDatasetUi>, DbError> {
    static SELECT_UI_CHROMIUM_DATASETS: FilterableSqlBuilder =
        FilterableSqlBuilder::new(include_str!("index/select_ui.sql"));

    Ok(tx
        .select_rows(&SELECT_UI_CHROMIUM_DATASETS, query)
        .await?
        .iter()
        .map(map_ui_row)
        .collect())
}

fn map_ui_row(row: &Row) -> ChromiumDatasetUi {
    ChromiumDatasetUi {
        id: row.get("id"),
        name: row.get("name"),
        delivered_at: row.get("delivered_at"),
        assay_name: row.get("assay_name"),
        assay_sample_multiplexing: row.get("assay_sample_multiplexing"),
        species: row.get("species"),
        project_id: row.get("project_id"),
        specimen_names: row.get("specimen_names"),
        specimen_tissues: row.get("specimen_tissues"),
    }
}

#[cfg(test)]
mod test {
    use cellnoor_types::{
        chromium_dataset::{
            ChromiumDatasetPredicateInner, ChromiumDatasetQuery, ChromiumDatasetUi,
        },
        operator::UuidOperator,
    };
    use pretty_assertions::assert_eq;

    use crate::{
        handlers::{
            chromium_datasets::{
                create::insert_test_chromium_dataset, index_ui::select_chromium_datasets_ui,
            },
            chromium_runs::create::TestChromiumRunKind,
        },
        state::dev_util::db_client_as_admin,
    };

    #[tokio::test(flavor = "multi_thread")]
    async fn select_with_filter() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let (_, inserted) =
            insert_test_chromium_dataset(&tx, TestChromiumRunKind::Standard, |_| ())
                .await
                .unwrap();

        let mut datasets = select_chromium_datasets_ui(
            &tx,
            &ChromiumDatasetQuery::from_filter(
                ChromiumDatasetPredicateInner::Id(UuidOperator::Eq(*inserted.record.id)).into(),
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

        let mut specimen_tissues: Vec<_> = inserted
            .specimens
            .iter()
            .map(|s| s.specimen.record.tissue.clone())
            .collect();
        specimen_tissues.sort();
        specimen_tissues.dedup();

        let expected = ChromiumDatasetUi {
            id: *inserted.record.id,
            name: inserted.record.name.clone(),
            delivered_at: inserted.record.delivered_at,
            assay_name: inserted.assay.name.clone(),
            assay_sample_multiplexing: inserted.assay.sample_multiplexing,
            species: specimen.species.species,
            project_id: specimen.project_id,
            specimen_names,
            specimen_tissues,
        };

        assert_eq!(datasets.len(), 1);
        datasets[0].specimen_names.sort();
        assert_eq!(datasets[0], expected);
    }
}
