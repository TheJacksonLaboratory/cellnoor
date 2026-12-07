use aide::{
    OperationOutput,
    generate::GenContext,
    openapi::{Operation, Response as OpenApiResponse, StatusCode as OpenApiStatusCode},
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use cellnoor_types::chromium_dataset::{ChromiumDatasetDetailed, ChromiumDatasetUpdate};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{self, DbError},
    error::error_response,
    handlers::{
        IdParam,
        chromium_datasets::{
            create::{
                any_reference_package_lacks_required_motifs,
                lacks_reference_packages_and_probe_sets,
            },
            show::select_chromium_dataset_by_id,
        },
        specific_error_inferred_early_responses,
    },
    state::AppState,
};

#[derive(Debug, Clone, thiserror::Error, serde::Serialize, schemars::JsonSchema, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UpdateChromiumDatasetError {
    #[error(
        "a cellranger-arc or cellranger-atac dataset needs reference packages with a motifs_url"
    )]
    ReferencePackageWithoutMotifs,
    #[error("a Chromium dataset needs at least one reference package or probe set")]
    NoReferencePackagesOrProbeSets,
    #[serde(untagged)]
    #[error(transparent)]
    Db(#[from] DbError),
}

impl IntoResponse for UpdateChromiumDatasetError {
    fn into_response(self) -> Response {
        let status = match &self {
            Self::ReferencePackageWithoutMotifs | Self::NoReferencePackagesOrProbeSets => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
            Self::Db(e) => e.status(),
        };

        error_response(status, self)
    }
}

impl OperationOutput for UpdateChromiumDatasetError {
    type Inner = Self;

    fn inferred_responses(
        ctx: &mut GenContext,
        operation: &mut Operation,
    ) -> Vec<(Option<OpenApiStatusCode>, OpenApiResponse)> {
        specific_error_inferred_early_responses::<Self>(ctx, operation)
    }
}

pub async fn update_chromium_dataset(
    State(state): State<AppState>,
    user: AuthUser,
    Path(IdParam { id }): Path<IdParam>,
    crate::extract::JsonExtractor(record): crate::extract::JsonExtractor<ChromiumDatasetUpdate>,
) -> Result<Json<ChromiumDatasetDetailed>, UpdateChromiumDatasetError> {
    state
        .in_transaction(user, async |tx| {
            update_chromium_dataset_by_id(tx, id, &record).await
        })
        .await
}

async fn update_chromium_dataset_by_id(
    tx: &db::Transaction<'_>,
    id: Uuid,
    update: &ChromiumDatasetUpdate,
) -> Result<ChromiumDatasetDetailed, UpdateChromiumDatasetError> {
    tx.update(id, update).await?;

    if lacks_reference_packages_and_probe_sets(tx, id).await? {
        return Err(UpdateChromiumDatasetError::NoReferencePackagesOrProbeSets);
    }

    if any_reference_package_lacks_required_motifs(tx, id).await? {
        return Err(UpdateChromiumDatasetError::ReferencePackageWithoutMotifs);
    }

    Ok(select_chromium_dataset_by_id(tx, id).await?)
}

#[cfg(test)]
mod tests {
    use cellnoor_types::{chromium_dataset::ChromiumDatasetUpdate, id::NoId};

    use crate::{
        handlers::{
            chromium_datasets::{
                create::insert_test_chromium_dataset,
                update::{UpdateChromiumDatasetError, update_chromium_dataset_by_id},
            },
            chromium_runs::create::TestChromiumRunKind,
            probe_sets::create::insert_test_predesigned_probe_set,
        },
        state::dev_util::{ToNonemptyString, db_client_as_admin},
    };

    #[tokio::test(flavor = "multi_thread")]
    async fn update() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let (_, ds) = insert_test_chromium_dataset(&tx, TestChromiumRunKind::Standard, |_| ())
            .await
            .unwrap();
        let id = *ds.record.id;

        let update = ChromiumDatasetUpdate {
            id: NoId,
            name: "newname".to_nonempty_string(),
            delivered_at: ds.record.delivered_at,
            pipeline_name: ds.record.pipeline_name,
            pipeline_command: ds.record.pipeline_command,
            pipeline_version: ds.record.pipeline_version,
            predesigned_probe_set_name: ds.record.predesigned_probe_set_name,
            custom_probe_set_name: ds.record.custom_probe_set_name,
            additional_data: Some(serde_json::json!({ "key": "value" })),
        };

        let updated = update_chromium_dataset_by_id(&tx, id, &update)
            .await
            .unwrap();

        pretty_assertions::assert_eq!(updated.record.additional_data, update.additional_data);

        let to_arc = ChromiumDatasetUpdate {
            pipeline_name: "cellranger-arc".to_nonempty_string(),
            pipeline_command: "count".to_nonempty_string(),
            pipeline_version: "2.1.0".to_nonempty_string(),
            ..update
        };

        pretty_assertions::assert_eq!(
            update_chromium_dataset_by_id(&tx, id, &to_arc)
                .await
                .unwrap_err(),
            UpdateChromiumDatasetError::ReferencePackageWithoutMotifs
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn removing_the_only_probe_set_fails() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let predesigned = insert_test_predesigned_probe_set(&tx).await.unwrap();

        let (new, ds) = insert_test_chromium_dataset(&tx, TestChromiumRunKind::Standard, |ds| {
            ds.reference_package_names = vec![];
            ds.record.predesigned_probe_set_name = Some(predesigned.name.clone());
        })
        .await
        .unwrap();

        let update = ChromiumDatasetUpdate {
            predesigned_probe_set_name: None,
            ..new.record
        };

        pretty_assertions::assert_eq!(
            update_chromium_dataset_by_id(&tx, *ds.record.id, &update)
                .await
                .unwrap_err(),
            UpdateChromiumDatasetError::NoReferencePackagesOrProbeSets
        );
    }
}
