use axum::{Json, extract::State};
use cellnoor_types::reference_package::ReferencePackage;

use crate::{
    auth::AuthUser,
    db::{self, DbError, Sql},
    state::AppState,
};

pub async fn index_reference_packages(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<ReferencePackage>>, DbError> {
    state
        .in_transaction(user, async |tx| select_reference_packages(tx).await)
        .await
}

async fn select_reference_packages(
    tx: &db::Transaction<'_>,
) -> Result<Vec<ReferencePackage>, DbError> {
    tx.query_into(&Sql::new(
        "select reference_package from reference_package order by name",
        vec![],
    ))
    .await
}

#[cfg(test)]
mod tests {
    use crate::{
        handlers::reference_packages::{
            create::{GENE_EXPRESSION_REFERENCE_PACKAGE, insert_test_reference_package},
            index::select_reference_packages,
        },
        state::dev_util::db_client_as_admin,
    };

    #[tokio::test(flavor = "multi_thread")]
    async fn select() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let name = insert_test_reference_package(&tx, GENE_EXPRESSION_REFERENCE_PACKAGE)
            .await
            .unwrap();

        let packages = select_reference_packages(&tx).await.unwrap();

        assert!(packages.iter().any(|p| p.name == name));
    }
}
