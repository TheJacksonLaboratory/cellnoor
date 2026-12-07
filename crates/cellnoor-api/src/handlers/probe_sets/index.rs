use axum::{Json, extract::State};
use cellnoor_types::probe_set::{CustomProbeSet, PredesignedProbeSet};

use crate::{
    auth::AuthUser,
    db::{self, DbError, Sql},
    state::AppState,
};

pub async fn index_predesigned_probe_sets(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<PredesignedProbeSet>>, DbError> {
    state
        .in_transaction(user, async |tx| select_predesigned_probe_sets(tx).await)
        .await
}

pub async fn index_custom_probe_sets(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<CustomProbeSet>>, DbError> {
    state
        .in_transaction(user, async |tx| select_custom_probe_sets(tx).await)
        .await
}

async fn select_predesigned_probe_sets(
    tx: &db::Transaction<'_>,
) -> Result<Vec<PredesignedProbeSet>, DbError> {
    tx.query_into(&Sql::new(
        "select predesigned_probe_set from predesigned_probe_set order by name",
        vec![],
    ))
    .await
}

async fn select_custom_probe_sets(
    tx: &db::Transaction<'_>,
) -> Result<Vec<CustomProbeSet>, DbError> {
    tx.query_into(&Sql::new(
        "select custom_probe_set from custom_probe_set order by name",
        vec![],
    ))
    .await
}

#[cfg(test)]
mod tests {
    use crate::{
        handlers::probe_sets::{
            create::{insert_test_custom_probe_set, insert_test_predesigned_probe_set},
            index::{select_custom_probe_sets, select_predesigned_probe_sets},
        },
        state::dev_util::db_client_as_admin,
    };

    #[tokio::test(flavor = "multi_thread")]
    async fn select_predesigned() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let probe_set = insert_test_predesigned_probe_set(&tx).await.unwrap();

        assert!(
            select_predesigned_probe_sets(&tx)
                .await
                .unwrap()
                .contains(&probe_set)
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn select_custom() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let probe_set = insert_test_custom_probe_set(&tx).await.unwrap();

        assert!(
            select_custom_probe_sets(&tx)
                .await
                .unwrap()
                .contains(&probe_set)
        );
    }
}
