use aide::axum::{
    ApiRouter,
    routing::{delete, get},
};
use cellnoor_types::reference_package::ReferencePackage;

use crate::{
    handlers::{
        delete_resource_by_name,
        reference_packages::{create_reference_package, index_reference_packages},
    },
    state::AppState,
};

pub(super) fn router() -> ApiRouter<AppState> {
    ApiRouter::new()
        .api_route(
            "/",
            get(index_reference_packages).post(create_reference_package),
        )
        .api_route(
            "/{name}",
            delete(delete_resource_by_name::<ReferencePackage>),
        )
}
