use axum::{Json, extract::State};
use cellnoor_types::probe_set::ProbeSet;

use crate::{
    auth::AuthUser,
    db::{self, DbError, Sql},
    state::AppState,
};

pub async fn index_probe_sets(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<ProbeSet>>, DbError> {
    state
        .in_transaction(user, async |tx| select_probe_sets(tx).await)
        .await
}

async fn select_probe_sets(tx: &db::Transaction<'_>) -> Result<Vec<ProbeSet>, DbError> {
    tx.query_into(&Sql::new(
        "select probe_set from probe_set order by panel_name",
        vec![],
    ))
    .await
}

#[cfg(test)]
mod tests {
    use crate::{
        handlers::probe_sets::{create::insert_test_probe_set, index::select_probe_sets},
        state::dev_util::db_client_as_admin,
    };

    #[tokio::test(flavor = "multi_thread")]
    async fn select() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let probe_set = insert_test_probe_set(&tx).await.unwrap();

        assert!(select_probe_sets(&tx).await.unwrap().contains(&probe_set));
    }
}
