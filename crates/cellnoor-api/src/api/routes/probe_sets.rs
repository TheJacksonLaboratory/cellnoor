use aide::axum::{
    ApiRouter,
    routing::{delete, get},
};
use cellnoor_types::probe_set::{CustomProbeSet, PredesignedProbeSet};

use crate::{
    handlers::{
        delete_resource_by_name,
        probe_sets::{
            create_custom_probe_set, create_predesigned_probe_set, index_custom_probe_sets,
            index_predesigned_probe_sets,
        },
    },
    state::AppState,
};

pub(super) fn router() -> ApiRouter<AppState> {
    ApiRouter::new()
        .api_route(
            "/predesigned",
            get(index_predesigned_probe_sets).post(create_predesigned_probe_set),
        )
        .api_route(
            "/predesigned/{name}",
            delete(delete_resource_by_name::<PredesignedProbeSet>),
        )
        .api_route(
            "/custom",
            get(index_custom_probe_sets).post(create_custom_probe_set),
        )
        .api_route(
            "/custom/{name}",
            delete(delete_resource_by_name::<CustomProbeSet>),
        )
}
