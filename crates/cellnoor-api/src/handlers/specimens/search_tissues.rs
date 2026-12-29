use axum::{
    Json,
    extract::{Query, State},
};
use cellnoor_types::nonempty::NonemptyString;
use postgres_types::ToSql;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::{
    auth::AuthUser,
    db::{self, DbError, Sql},
    state::AppState,
};

#[derive(Clone, Debug, Deserialize, JsonSchema)]
pub struct TissueQuery {
    trgm_similar_to: Option<String>,
}

pub async fn search_tissues(
    State(state): State<AppState>,
    user: AuthUser,
    Query(TissueQuery { trgm_similar_to }): Query<TissueQuery>,
) -> Result<Json<Vec<NonemptyString>>, DbError> {
    state
        .in_transaction(user, async |tx| {
            select_matching_tissues(tx, trgm_similar_to.as_deref()).await
        })
        .await
}

// Visibility required for tests
async fn select_matching_tissues(
    tx: &db::Transaction<'_>,
    search_term: Option<&str>,
) -> Result<Vec<NonemptyString>, DbError> {
    let (query, params) = match &search_term {
        Some(s) => (
            "select distinct tissue, word_similarity($1, tissue) as word_sml, similarity($1, \
             tissue) as sml from specimen where word_similarity($1, tissue) > 0.25 order by \
             word_sml desc, sml desc limit 50",
            vec![s as &(dyn ToSql + Sync)],
        ),
        None => (
            "select distinct tissue from specimen order by tissue",
            Vec::new(),
        ),
    };

    let query = Sql::new(query, params);

    tx.query_into(&query).await
}
