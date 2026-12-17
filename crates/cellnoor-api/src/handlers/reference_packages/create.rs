use axum::{Json, extract::State};
#[cfg(any(test, feature = "dev"))]
use cellnoor_types::nonempty::NonemptyString;
use cellnoor_types::reference_package::ReferencePackage;

use crate::{
    auth::AuthUser,
    db::{self, DbError, FieldValues, Insert, Sql},
    state::AppState,
};

pub async fn create_reference_package(
    State(state): State<AppState>,
    user: AuthUser,
    crate::extract::JsonExtractor(new): crate::extract::JsonExtractor<ReferencePackage>,
) -> Result<Json<ReferencePackage>, DbError> {
    state
        .in_transaction(user, async |tx| insert_reference_package(tx, &new).await)
        .await
}

pub(crate) async fn insert_reference_package(
    tx: &db::Transaction<'_>,
    new: &ReferencePackage,
) -> Result<ReferencePackage, DbError> {
    tx.insert(new).await?;

    tx.query_one_into(&Sql::new(
        "select reference_package from reference_package where name = $1::case_insensitive_text",
        vec![&new.name],
    ))
    .await
}

impl Insert for ReferencePackage {
    type Field = &'static str;

    fn fields(&self) -> FieldValues<'_, Self::Field> {
        let Self {
            name,
            reference_json,
            genomes,
            motifs_url,
            provider,
            download_url,
            build_notes,
            source_urls,
        } = self;

        vec![
            ("name", name),
            ("reference_json", reference_json),
            ("genomes", genomes),
            ("motifs_url", motifs_url),
            ("provider", provider),
            ("download_url", download_url),
            ("build_notes", build_notes),
            ("source_urls", source_urls),
        ]
    }
}

#[cfg(any(test, feature = "dev"))]
pub(crate) const GENE_EXPRESSION_REFERENCE_PACKAGE: &str =
    include_str!("test-data/refdata-gex-GRCh38_and_GRCm39-2024-A.json");

#[cfg(test)]
pub(crate) const VDJ_REFERENCE_PACKAGE: &str =
    include_str!("test-data/refdata-cellranger-vdj-GRCh38-alts-ensembl-7.1.0.json");

#[cfg(test)]
pub(crate) const ARC_REFERENCE_PACKAGE: &str =
    include_str!("test-data/refdata-cellranger-arc-GRCh38-2024-A.json");

#[cfg(any(test, feature = "dev"))]
pub(crate) async fn insert_test_reference_package(
    tx: &db::Transaction<'_>,
    package: &str,
) -> Result<NonemptyString, DbError> {
    let package: ReferencePackage =
        serde_json::from_str(package).expect("test reference packages should be valid");

    tx.lock_table("reference_package").await?;

    let existing: Vec<NonemptyString> = tx
        .query_into(&Sql::new(
            "select name from reference_package where name = $1::case_insensitive_text",
            vec![&package.name],
        ))
        .await?;

    if existing.is_empty() {
        tx.insert(&package).await?;
    }

    Ok(package.name)
}

#[cfg(test)]
pub(crate) fn renamed_test_reference_package(package: &str) -> serde_json::Value {
    let mut package: serde_json::Value = serde_json::from_str(package).unwrap();
    package["name"] = uuid::Uuid::new_v4().to_string().into();

    package
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use cellnoor_types::reference_package::ReferencePackage;
    use pretty_assertions::assert_eq;
    use serde_json::{Value, json};

    use super::{
        ARC_REFERENCE_PACKAGE, GENE_EXPRESSION_REFERENCE_PACKAGE, VDJ_REFERENCE_PACKAGE,
        insert_reference_package, insert_test_reference_package, renamed_test_reference_package,
    };
    use crate::{db::DbError, state::dev_util::db_client_as_admin};

    #[tokio::test(flavor = "multi_thread")]
    async fn insert() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        for package in [
            GENE_EXPRESSION_REFERENCE_PACKAGE,
            VDJ_REFERENCE_PACKAGE,
            ARC_REFERENCE_PACKAGE,
        ] {
            insert_test_reference_package(&tx, package).await.unwrap();
        }
    }

    fn custom_test_reference_package() -> Value {
        let mut package = renamed_test_reference_package(GENE_EXPRESSION_REFERENCE_PACKAGE);
        package["provider"] = json!("custom");
        package["download_url"] = Value::Null;
        package["build_notes"] = json!("notes");
        package["source_urls"] = json!(["https://ftp.ensembl.org/pub"]);

        package
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn inserted_package_round_trips() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        for new in [
            renamed_test_reference_package(ARC_REFERENCE_PACKAGE),
            custom_test_reference_package(),
        ] {
            let new: ReferencePackage = serde_json::from_value(new).unwrap();

            assert_eq!(insert_reference_package(&tx, &new).await.unwrap(), new);
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn genomes_must_match_reference_json() {
        let mut misnamed = renamed_test_reference_package(GENE_EXPRESSION_REFERENCE_PACKAGE);
        misnamed["genomes"][1]["name"] = json!("mm10");

        let mut wrong_case = renamed_test_reference_package(GENE_EXPRESSION_REFERENCE_PACKAGE);
        wrong_case["genomes"][0]["name"] = json!("grch38");

        let mut reordered = renamed_test_reference_package(GENE_EXPRESSION_REFERENCE_PACKAGE);
        reordered["genomes"].as_array_mut().unwrap().reverse();

        let mut missing = renamed_test_reference_package(GENE_EXPRESSION_REFERENCE_PACKAGE);
        missing["genomes"].as_array_mut().unwrap().pop();

        let mut duplicated = renamed_test_reference_package(GENE_EXPRESSION_REFERENCE_PACKAGE);
        let genome = duplicated["genomes"][0].clone();
        duplicated["genomes"].as_array_mut().unwrap().push(genome);

        for new in [misnamed, wrong_case, reordered, missing, duplicated] {
            let mut client = db_client_as_admin().await;
            let tx = client.begin().await.unwrap();

            let new: ReferencePackage = serde_json::from_value(new).unwrap();

            assert_matches!(
                insert_reference_package(&tx, &new).await.unwrap_err(),
                DbError::DataConstraint { message, .. } if message.contains("genomes_match_reference_json")
            );
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn source_must_be_specified() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let mut new = renamed_test_reference_package(ARC_REFERENCE_PACKAGE);
        new["download_url"] = Value::Null;
        let new: ReferencePackage = serde_json::from_value(new).unwrap();

        assert_matches!(
            insert_reference_package(&tx, &new).await.unwrap_err(),
            DbError::DataConstraint { message, .. } if message.contains("source_is_specified")
        );
    }
}
