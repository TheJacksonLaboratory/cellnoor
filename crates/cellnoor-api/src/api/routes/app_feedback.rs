use aide::axum::{
    ApiRouter,
    routing::{delete, post},
};
use cellnoor_types::app_feedback::NewAppFeedback;

use crate::{
    handlers::{
        app_feedback::{create_app_feedback, index_app_feedback},
        delete_resource,
    },
    state::AppState,
};

pub(super) fn router() -> ApiRouter<AppState> {
    ApiRouter::new()
        .api_route("/", post(create_app_feedback).get(index_app_feedback))
        .nest("/{id}", id_router())
}

fn id_router() -> ApiRouter<AppState> {
    ApiRouter::new().api_route("/", delete(delete_resource::<NewAppFeedback>))
}
