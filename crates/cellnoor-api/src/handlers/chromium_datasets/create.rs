use aide::{
    OperationOutput,
    generate::GenContext,
    openapi::{Operation, Response as OpenApiResponse, StatusCode as OpenApiStatusCode},
};
use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use cellnoor_types::{
    Relation,
    chromium_dataset::{
        ChromiumDatasetDetailed, ChromiumDatasetField, NewChromiumDataset, NewChromiumDatasetRecord,
    },
    nonempty::NonemptyString,
};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{self, DbError, FieldValues, Insert, Sql},
    error::error_response,
    handlers::{
        chromium_datasets::show::select_chromium_dataset_by_id,
        specific_error_inferred_early_responses,
    },
    state::AppState,
};

#[derive(Debug, Clone, thiserror::Error, serde::Serialize, schemars::JsonSchema, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CreateChromiumDatasetError {
    #[error("all libraries in a Chromium dataset must come from the same GEM well")]
    LibrariesFromDifferentGemWells,
    #[error("cannot have multiple instances of the same library type in one Chromium dataset")]
    DuplicateLibraryType,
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

impl CreateChromiumDatasetError {
    fn status(&self) -> StatusCode {
        match self {
            Self::LibrariesFromDifferentGemWells
            | Self::DuplicateLibraryType
            | Self::ReferencePackageWithoutMotifs
            | Self::NoReferencePackagesOrProbeSets => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Db(e) => e.status(),
        }
    }
}

impl IntoResponse for CreateChromiumDatasetError {
    fn into_response(self) -> Response {
        error_response(self.status(), self)
    }
}

impl OperationOutput for CreateChromiumDatasetError {
    type Inner = Self;

    fn inferred_responses(
        ctx: &mut GenContext,
        operation: &mut Operation,
    ) -> Vec<(Option<OpenApiStatusCode>, OpenApiResponse)> {
        specific_error_inferred_early_responses::<Self>(ctx, operation)
    }
}

pub async fn create_chromium_dataset(
    State(state): State<AppState>,
    user: AuthUser,
    crate::extract::JsonExtractor(record): crate::extract::JsonExtractor<NewChromiumDataset>,
) -> Result<Json<ChromiumDatasetDetailed>, CreateChromiumDatasetError> {
    state
        .in_transaction(user, async |tx| insert_chromium_dataset(tx, record).await)
        .await
}

async fn insert_chromium_dataset(
    tx: &db::Transaction<'_>,
    NewChromiumDataset {
        record,
        library_ids,
        reference_package_names,
    }: NewChromiumDataset,
) -> Result<ChromiumDatasetDetailed, CreateChromiumDatasetError> {
    validate_libraries_have_same_gem_well(tx, library_ids.as_ref()).await?;

    let id = tx.insert_returning_id(&record).await?;

    insert_chromium_dataset_libraries(tx, id, library_ids.as_ref()).await?;
    insert_chromium_dataset_reference_packages(tx, id, &reference_package_names).await?;

    if lacks_reference_packages_and_probe_sets(tx, id).await? {
        return Err(CreateChromiumDatasetError::NoReferencePackagesOrProbeSets);
    }

    if any_reference_package_lacks_required_motifs(tx, id).await? {
        return Err(CreateChromiumDatasetError::ReferencePackageWithoutMotifs);
    }

    Ok(select_chromium_dataset_by_id(tx, id).await?)
}

pub(crate) async fn validate_libraries_have_same_gem_well(
    tx: &db::Transaction<'_>,
    library_ids: &[Uuid],
) -> Result<(), CreateChromiumDatasetError> {
    static SELECT_N_GEM_WELLS_AND_LIBRARY_TYPES: &str =
        include_str!("create/select_n_gem_wells_and_lib_types.sql");

    let sql = Sql::new(SELECT_N_GEM_WELLS_AND_LIBRARY_TYPES, vec![&library_ids]);

    let (n_gem_wells, n_library_types): (i64, i64) = tx
        .query_one(&sql)
        .await
        .map(|row| (row.get("n_gem_wells"), row.get("n_library_types")))?;

    if n_gem_wells != 1 {
        return Err(CreateChromiumDatasetError::LibrariesFromDifferentGemWells);
    }

    if i64::try_from(library_ids.len()).expect("this number is literally always less than 4")
        != n_library_types
    {
        return Err(CreateChromiumDatasetError::DuplicateLibraryType);
    }

    Ok(())
}

pub(super) async fn any_reference_package_lacks_required_motifs(
    tx: &db::Transaction<'_>,
    dataset_id: Uuid,
) -> Result<bool, DbError> {
    static SELECT: &str = include_str!("create/select_lacks_motifs.sql");

    tx.query_one_into(&Sql::new(SELECT, vec![&dataset_id]))
        .await
}

pub(super) async fn lacks_reference_packages_and_probe_sets(
    tx: &db::Transaction<'_>,
    dataset_id: Uuid,
) -> Result<bool, DbError> {
    static SELECT: &str = include_str!("create/select_lacks_reference_packages_and_probe_sets.sql");

    tx.query_one_into(&Sql::new(SELECT, vec![&dataset_id]))
        .await
}

async fn insert_chromium_dataset_libraries(
    tx: &db::Transaction<'_>,
    dataset_id: Uuid,
    library_ids: &[Uuid],
) -> Result<(), DbError> {
    let rows: Vec<_> = library_ids
        .iter()
        .map(|&library_id| NewChromiumDatasetLibrary {
            dataset_id,
            library_id,
        })
        .collect();

    tx.insert_many(&rows).await
}

struct NewChromiumDatasetLibrary {
    dataset_id: Uuid,
    library_id: Uuid,
}

impl Relation for NewChromiumDatasetLibrary {
    const NAME: &'static str = "chromium_dataset_library";
}

impl Insert for NewChromiumDatasetLibrary {
    type Field = &'static str;

    fn fields(&self) -> FieldValues<'_, Self::Field> {
        let Self {
            dataset_id,
            library_id,
        } = self;

        vec![("dataset_id", dataset_id), ("library_id", library_id)]
    }
}

async fn insert_chromium_dataset_reference_packages(
    tx: &db::Transaction<'_>,
    dataset_id: Uuid,
    reference_package_names: &[NonemptyString],
) -> Result<(), DbError> {
    let rows: Vec<_> = reference_package_names
        .iter()
        .map(
            |reference_package_name| NewChromiumDatasetReferencePackage {
                dataset_id,
                reference_package_name,
            },
        )
        .collect();

    tx.insert_many(&rows).await
}

struct NewChromiumDatasetReferencePackage<'a> {
    dataset_id: Uuid,
    reference_package_name: &'a NonemptyString,
}

impl Relation for NewChromiumDatasetReferencePackage<'_> {
    const NAME: &'static str = "chromium_dataset_reference_package";
}

impl Insert for NewChromiumDatasetReferencePackage<'_> {
    type Field = &'static str;

    fn fields(&self) -> FieldValues<'_, Self::Field> {
        let Self {
            dataset_id,
            reference_package_name,
        } = self;

        vec![
            ("dataset_id", dataset_id),
            ("reference_package_name", reference_package_name),
        ]
    }
}

impl Insert for NewChromiumDatasetRecord {
    type Field = ChromiumDatasetField;

    fn fields(&self) -> FieldValues<'_, Self::Field> {
        use ChromiumDatasetField::{
            AdditionalData, CustomProbeSetName, DeliveredAt, Name, PipelineCommand, PipelineName,
            PipelineVersion, PredesignedProbeSetName,
        };

        let Self {
            id: _,
            name,
            delivered_at,
            pipeline_name,
            pipeline_command,
            pipeline_version,
            predesigned_probe_set_name,
            custom_probe_set_name,
            additional_data,
        } = self;

        vec![
            (Name, name),
            (DeliveredAt, delivered_at),
            (PipelineName, pipeline_name),
            (PipelineCommand, pipeline_command),
            (PipelineVersion, pipeline_version),
            (PredesignedProbeSetName, predesigned_probe_set_name),
            (CustomProbeSetName, custom_probe_set_name),
            (AdditionalData, additional_data),
        ]
    }
}

#[cfg(any(test, feature = "dev"))]
pub async fn insert_test_chromium_dataset<F>(
    tx: &db::Transaction<'_>,
    run_kind: crate::handlers::chromium_runs::create::TestChromiumRunKind,
    mut modify: F,
) -> Result<(NewChromiumDataset, ChromiumDatasetDetailed), CreateChromiumDatasetError>
where
    F: FnMut(&mut NewChromiumDataset),
{
    use cellnoor_types::{id::NoId, nonempty::NonemptyVec};
    use jiff::Timestamp;

    use crate::{
        handlers::{
            libraries::create::insert_test_library,
            reference_packages::create::{
                GENE_EXPRESSION_REFERENCE_PACKAGE, insert_test_reference_package,
            },
        },
        state::dev_util::ToNonemptyString,
    };

    let reference_package_name =
        insert_test_reference_package(tx, GENE_EXPRESSION_REFERENCE_PACKAGE).await?;
    let (_, library) = insert_test_library(tx, run_kind, |_| ()).await?;

    let mut new = NewChromiumDataset {
        record: NewChromiumDatasetRecord {
            id: NoId,
            name: crate::db::dummy_data::random_name_for("chromium_dataset"),
            delivered_at: Timestamp::now(),
            pipeline_name: "cellranger".to_nonempty_string(),
            pipeline_command: "multi".to_nonempty_string(),
            pipeline_version: "10.1.0".to_nonempty_string(),
            predesigned_probe_set_name: None,
            custom_probe_set_name: None,
            additional_data: None,
        },
        library_ids: NonemptyVec::new(vec![*library.library.record.id]).unwrap(),
        reference_package_names: vec![reference_package_name],
    };

    modify(&mut new);

    let inserted = insert_chromium_dataset(tx, new.clone()).await?;

    Ok((new, inserted))
}

#[cfg(test)]
pub(crate) mod test {
    use std::assert_matches;

    use cellnoor_types::{
        chromium_dataset::{NewChromiumDataset, NewChromiumDatasetRecord},
        id::NoId,
        nonempty::{NonemptyString, NonemptyVec},
        reference_package::ReferencePackage,
    };
    use jiff::Timestamp;
    use pretty_assertions::assert_eq;

    use super::insert_test_chromium_dataset;
    use crate::{
        db::DbError,
        handlers::{
            chromium_datasets::create::{CreateChromiumDatasetError, insert_chromium_dataset},
            chromium_runs::create::TestChromiumRunKind,
            libraries::create::insert_test_library,
            probe_sets::create::{insert_test_custom_probe_set, insert_test_predesigned_probe_set},
            reference_packages::create::{
                ARC_REFERENCE_PACKAGE, GENE_EXPRESSION_REFERENCE_PACKAGE, VDJ_REFERENCE_PACKAGE,
                insert_test_reference_package,
            },
        },
        state::dev_util::{ToNonemptyString, db_client_as_admin},
    };

    #[tokio::test(flavor = "multi_thread")]
    async fn insert() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        insert_test_chromium_dataset(&tx, TestChromiumRunKind::Standard, |_| ())
            .await
            .unwrap();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn libraries_from_different_gem_wells_fail() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let (_, library1) = insert_test_library(&tx, TestChromiumRunKind::Standard, |_| ())
            .await
            .unwrap();
        let (_, library2) = insert_test_library(&tx, TestChromiumRunKind::Standard, |_| ())
            .await
            .unwrap();

        let new = NewChromiumDataset {
            record: NewChromiumDatasetRecord {
                id: NoId,
                name: crate::db::dummy_data::random_name_for("chromium_dataset"),
                delivered_at: Timestamp::now(),
                pipeline_name: "cellranger".to_nonempty_string(),
                pipeline_command: "multi".to_nonempty_string(),
                pipeline_version: "10.1.0".to_nonempty_string(),
                predesigned_probe_set_name: None,
                custom_probe_set_name: None,
                additional_data: None,
            },
            library_ids: NonemptyVec::new(vec![
                *library1.library.record.id,
                *library2.library.record.id,
            ])
            .unwrap(),
            reference_package_names: vec!["nonexistent".to_nonempty_string()],
        };

        let err = insert_chromium_dataset(&tx, new).await.unwrap_err();

        assert_eq!(
            err,
            CreateChromiumDatasetError::LibrariesFromDifferentGemWells
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn several_reference_packages_and_a_probe_set() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let gene_expression = insert_test_reference_package(&tx, GENE_EXPRESSION_REFERENCE_PACKAGE)
            .await
            .unwrap();
        let vdj = insert_test_reference_package(&tx, VDJ_REFERENCE_PACKAGE)
            .await
            .unwrap();
        let predesigned = insert_test_predesigned_probe_set(&tx).await.unwrap();

        let (_, dataset) = insert_test_chromium_dataset(&tx, TestChromiumRunKind::Standard, |ds| {
            ds.reference_package_names = vec![vdj.clone(), gene_expression.clone()];
            ds.record.predesigned_probe_set_name = Some(predesigned.name.clone());
        })
        .await
        .unwrap();

        let reference_package_names: Vec<_> = dataset
            .reference_packages
            .iter()
            .map(|p| p.name.clone())
            .collect();

        assert_eq!(reference_package_names, [vdj, gene_expression]);
        assert_eq!(dataset.predesigned_probe_set, Some(predesigned.header));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn two_probe_sets_and_no_reference_packages() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let predesigned = insert_test_predesigned_probe_set(&tx).await.unwrap();
        let custom = insert_test_custom_probe_set(&tx).await.unwrap();

        let (_, dataset) = insert_test_chromium_dataset(&tx, TestChromiumRunKind::Standard, |ds| {
            ds.reference_package_names = vec![];
            ds.record.predesigned_probe_set_name = Some(predesigned.name.clone());
            ds.record.custom_probe_set_name = Some(custom.name.clone());
        })
        .await
        .unwrap();

        assert_eq!(
            dataset.reference_packages,
            [] as [cellnoor_types::reference_package::ReferencePackage; 0]
        );
        assert_eq!(dataset.predesigned_probe_set, Some(predesigned.header));
        assert_eq!(dataset.custom_probe_set, Some(custom.header));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn custom_probe_set_without_predesigned_probe_set_fails() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let custom = insert_test_custom_probe_set(&tx).await.unwrap();

        let err = insert_test_chromium_dataset(&tx, TestChromiumRunKind::Standard, |ds| {
            ds.record.custom_probe_set_name = Some(custom.name.clone());
        })
        .await
        .unwrap_err();

        assert_matches!(
            err,
            CreateChromiumDatasetError::Db(DbError::DataConstraint { .. })
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn no_reference_packages_or_probe_sets_fails() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let err = insert_test_chromium_dataset(&tx, TestChromiumRunKind::Standard, |ds| {
            ds.reference_package_names = vec![];
        })
        .await
        .unwrap_err();

        assert_eq!(
            err,
            CreateChromiumDatasetError::NoReferencePackagesOrProbeSets
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn arc_and_atac_datasets_need_reference_packages_with_motifs() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let gene_expression = insert_test_reference_package(&tx, GENE_EXPRESSION_REFERENCE_PACKAGE)
            .await
            .unwrap();
        let arc = insert_test_reference_package(&tx, ARC_REFERENCE_PACKAGE)
            .await
            .unwrap();
        let predesigned = insert_test_predesigned_probe_set(&tx).await.unwrap();

        for (pipeline_name, pipeline_version) in
            [("cellranger-arc", "2.1.0"), ("cellranger-atac", "2.2.0")]
        {
            let insert = async |reference_package_names: Vec<NonemptyString>| {
                insert_test_chromium_dataset(&tx, TestChromiumRunKind::Standard, |ds| {
                    ds.record.pipeline_name = pipeline_name.to_nonempty_string();
                    ds.record.pipeline_command = "count".to_nonempty_string();
                    ds.record.pipeline_version = pipeline_version.to_nonempty_string();
                    ds.record.predesigned_probe_set_name = Some(predesigned.name.clone());
                    ds.reference_package_names = reference_package_names.clone();
                })
                .await
            };

            for reference_package_names in [vec![], vec![gene_expression.clone()]] {
                assert_eq!(
                    insert(reference_package_names).await.unwrap_err(),
                    CreateChromiumDatasetError::ReferencePackageWithoutMotifs
                );
            }

            insert(vec![arc.clone()]).await.unwrap();
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn reference_package_in_use_cannot_be_deleted() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let (_, dataset) = insert_test_chromium_dataset(&tx, TestChromiumRunKind::Standard, |_| ())
            .await
            .unwrap();

        let error = tx
            .delete_by_name::<ReferencePackage>(&dataset.reference_packages[0].name)
            .await
            .unwrap_err();

        assert_matches!(error, DbError::InvalidReference { .. });
    }
}
