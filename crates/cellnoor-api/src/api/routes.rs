use aide::{
    axum::ApiRouter,
    openapi::{ApiKeyLocation, OpenApi, SecurityScheme},
    redoc::Redoc,
};
use axum::{Json, Router, routing::get};

use crate::state::AppState;

mod accounts;
mod api_keys;
mod app_feedback;
mod bot_accounts;
mod cdna;
mod chromium_datasets;
mod chromium_runs;
pub(super) mod file_auth;
mod index_sets;
mod institutions;
mod libraries;
mod multiplexing_tags;
mod people;
mod probe_sets;
mod projects;
mod reference_packages;
mod specimens;
mod suspension_pools;
mod suspensions;
mod tenx_assays;

pub fn router() -> (OpenApi, Router<AppState>) {
    let router = ApiRouter::new()
        .route("/health", get(async || "ok"))
        .route("/openapi.json", aide::axum::routing::get(show_api_docs))
        .route(
            "/docs/redoc",
            get(Redoc::new("/api/openapi.json")
                .with_title("cellnoor RESTful API")
                .axum_handler()),
        )
        .nest("/app-feedback", app_feedback::router())
        .nest("/institutions", institutions::router())
        .nest("/people", people::router())
        .nest("/accounts", accounts::router())
        .nest("/bot-accounts", bot_accounts::router())
        .nest("/api-keys", api_keys::router())
        .nest("/projects", projects::router())
        .nest("/index-sets", index_sets::router())
        .nest("/10x-assays", tenx_assays::router())
        .nest("/reference-packages", reference_packages::router())
        .nest("/probe-sets", probe_sets::router())
        .nest("/multiplexing-tags", multiplexing_tags::router())
        .nest("/specimens", specimens::router())
        .nest("/suspensions", suspensions::router())
        .nest("/suspension-pools", suspension_pools::router())
        .nest("/chromium-runs", chromium_runs::router())
        .nest("/cdna", cdna::router())
        .nest("/libraries", libraries::router())
        .nest("/chromium-datasets", chromium_datasets::router());

    let mut api_docs = OpenApi::default();

    #[expect(clippy::default_trait_access)]
    let router = router.finish_api_with(&mut api_docs, |api_docs| {
        api_docs
            .title("cellnoor RESTful API")
            .security_scheme(
                "api_key",
                SecurityScheme::ApiKey {
                    location: ApiKeyLocation::Header,
                    name: "x-api-key".to_owned(),
                    extensions: Default::default(),
                    description: None,
                },
            )
            .security_requirement("api_key")
    });

    (api_docs, router)
}

const OPEN_API_DOCS: &[u8] = include_bytes!("../../openapi.json");

async fn show_api_docs() -> Json<serde_json::Value> {
    axum::Json(serde_json::from_slice(OPEN_API_DOCS).unwrap())
}

#[cfg(test)]
mod tests {
    use crate::api::{router, routes::show_api_docs};

    #[tokio::test(flavor = "multi_thread")]
    async fn committed_api_docs_match_generated() {
        let axum::Json(committed) = show_api_docs().await;

        let (generated, _) = router();
        let generated = serde_json::to_value(generated).unwrap();

        assert_eq!(committed, generated);
    }
}
