use aide::axum::{
    ApiRouter,
    routing::{get, post},
};
use axum::{
    Json,
    extract::{Query, State},
};
use cellnoor_types::specimen::{
    SavedSpecimenRecord, SimpleSpecimenQuery, SpecimenCompact, SpecimenDetailed, SpecimenQuery,
};

use crate::{
    auth::AuthUser,
    db::DbError,
    handlers::{
        delete_resource,
        specimens::{
            create_specimen, create_specimen_measurement, index_specimens,
            index_specimens_detailed, remove_specimen_measurements, search_tissues, show_specimen,
            update_specimen,
        },
    },
    state::AppState,
};

pub(super) fn router() -> ApiRouter<AppState> {
    ApiRouter::new()
        .api_route("/", post(create_specimen).get(index_specimens_simple))
        .api_route("/detailed", get(index_specimens_detailed_simple))
        .api_route("/search", post(index_specimens))
        .api_route("/search/detailed", post(index_specimens_detailed))
        .api_route("/tissues", get(search_tissues))
        .nest("/{id}", id_router())
}

fn id_router() -> ApiRouter<AppState> {
    ApiRouter::new()
        .api_route(
            "/",
            get(show_specimen)
                .put(update_specimen)
                .delete(delete_resource::<SavedSpecimenRecord>),
        )
        .api_route(
            "/measurements",
            post(create_specimen_measurement).delete(remove_specimen_measurements),
        )
}

async fn index_specimens_simple(
    state: State<AppState>,
    user: AuthUser,
    Query(q): Query<SimpleSpecimenQuery>,
) -> Result<Json<Vec<SpecimenCompact>>, DbError> {
    index_specimens(
        state,
        user,
        crate::extract::JsonExtractor(SpecimenQuery::from_simple_query(q)),
    )
    .await
}

async fn index_specimens_detailed_simple(
    state: State<AppState>,
    user: AuthUser,
    Query(q): Query<SimpleSpecimenQuery>,
) -> Result<Json<Vec<SpecimenDetailed>>, DbError> {
    index_specimens_detailed(
        state,
        user,
        crate::extract::JsonExtractor(SpecimenQuery::from_simple_query(q)),
    )
    .await
}
