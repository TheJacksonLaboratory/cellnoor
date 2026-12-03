use aide::axum::{
    ApiRouter,
    routing::{delete, get},
};
use axum::extract::DefaultBodyLimit;
use cellnoor_types::probe_set::ProbeSet;

use crate::{
    handlers::{
        delete_resource,
        probe_sets::{create_probe_set, index_probe_sets},
    },
    state::AppState,
};

pub(super) fn router() -> ApiRouter<AppState> {
    ApiRouter::new()
        .api_route("/", get(index_probe_sets).post(create_probe_set))
        .api_route("/{id}", delete(delete_resource::<ProbeSet>))
        .layer(DefaultBodyLimit::max(64 * 1024 * 1024))
}
