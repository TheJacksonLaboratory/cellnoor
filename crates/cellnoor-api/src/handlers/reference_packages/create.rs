use axum::{Json, extract::State};
use cellnoor_types::reference_package::{
    NewReferencePackage, ReferencePackage, ReferencePackageProvenance, ReferencePackageProvider,
};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{self, DbError, FieldValues, Insert, Sql},
    state::AppState,
};

pub async fn create_reference_package(
    State(state): State<AppState>,
    user: AuthUser,
    crate::extract::JsonExtractor(new): crate::extract::JsonExtractor<NewReferencePackage>,
) -> Result<Json<ReferencePackage>, DbError> {
    state
        .in_transaction(user, async |tx| insert_reference_package(tx, &new).await)
        .await
}

pub(crate) async fn insert_reference_package(
    tx: &db::Transaction<'_>,
    new: &NewReferencePackage,
) -> Result<ReferencePackage, DbError> {
    let id = tx.insert_returning_id(new).await?;

    select_reference_package_by_id(tx, id).await
}

async fn select_reference_package_by_id(
    tx: &db::Transaction<'_>,
    id: Uuid,
) -> Result<ReferencePackage, DbError> {
    tx.query_one_into(&Sql::new(
        "select reference_package from reference_package where id = $1",
        vec![&id],
    ))
    .await
}

impl Insert for NewReferencePackage {
    type Field = &'static str;

    fn fields(&self) -> FieldValues<'_, Self::Field> {
        let Self {
            name,
            reference_json,
            genomes,
            motifs_url,
            provenance,
        } = self;

        let mut fields: FieldValues<'_, Self::Field> = vec![
            ("name", name),
            ("reference_json", reference_json),
            ("genomes", genomes),
            ("motifs_url", motifs_url),
        ];

        match provenance {
            ReferencePackageProvenance::TenxGenomics { download_url } => {
                fields.push(("provider", &ReferencePackageProvider::TenxGenomics));
                fields.push(("download_url", download_url));
            }
            ReferencePackageProvenance::Custom {
                build_notes,
                source_urls,
            } => {
                fields.push(("provider", &ReferencePackageProvider::Custom));
                fields.push(("build_notes", build_notes));
                fields.push(("source_urls", source_urls));
            }
        }

        fields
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
) -> Result<Uuid, DbError> {
    let package: NewReferencePackage =
        serde_json::from_str(package).expect("test reference packages should be valid");

    tx.lock_table("reference_package").await?;

    let existing: Vec<Uuid> = tx
        .query_into(&Sql::new(
            "select id from reference_package where name = $1::case_insensitive_text",
            vec![&package.name],
        ))
        .await?;

    if let Some(&id) = existing.first() {
        return Ok(id);
    }

    tx.insert_returning_id(&package).await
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

    use cellnoor_types::reference_package::NewReferencePackage;
    use pretty_assertions::assert_eq;
    use serde_json::{Value, json};

    use super::{
        ARC_REFERENCE_PACKAGE, GENE_EXPRESSION_REFERENCE_PACKAGE, VDJ_REFERENCE_PACKAGE, insert_reference_package, insert_test_reference_package,
        renamed_test_reference_package,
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

    fn without_null_fields(mut package: Value) -> Value {
        package
            .as_object_mut()
            .unwrap()
            .retain(|_, value| !value.is_null());

        package
    }

    fn with_flat_provenance(mut package: Value) -> Value {
        let fields = package.as_object_mut().unwrap();
        let Some(Value::Object(provenance)) = fields.remove("provenance") else {
            panic!("test reference packages should have a provenance");
        };
        fields.extend(provenance);

        package
    }

    fn custom_test_reference_package() -> Value {
        let mut package = renamed_test_reference_package(GENE_EXPRESSION_REFERENCE_PACKAGE);
        package["provenance"] = json!({
            "provider": "custom",
            "build_notes": "added eGFP to the GRCh38 FASTA and GTF",
            "source_urls": ["https://ftp.ensembl.org/pub/release-109/"]
        });

        package
    }

    // A saved package has a column for every provider's provenance, so the ones
    // that don't belong to its provider are null
    #[tokio::test(flavor = "multi_thread")]
    async fn inserted_package_round_trips() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        for new in [
            renamed_test_reference_package(ARC_REFERENCE_PACKAGE),
            custom_test_reference_package(),
        ] {

            let inserted =
                insert_reference_package(&tx, &serde_json::from_value(new.clone()).unwrap())
                    .await
                    .unwrap();

            let mut inserted = serde_json::to_value(inserted).unwrap();
            inserted.as_object_mut().unwrap().remove("id");

            assert_eq!(
                without_null_fields(inserted),
                without_null_fields(with_flat_provenance(new))
            );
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

            let new: NewReferencePackage = serde_json::from_value(new).unwrap();

            assert_matches!(
                insert_reference_package(&tx, &new).await.unwrap_err(),
                DbError::DataConstraint { message, .. } if message.contains("genomes_match_reference_json")
            );
        }
    }

    #[test]
    fn provenance_must_match_provider() {
        let mut tenx_without_download_url = renamed_test_reference_package(ARC_REFERENCE_PACKAGE);
        tenx_without_download_url["provenance"]["download_url"] = Value::Null;

        let mut tenx_with_build_notes = renamed_test_reference_package(ARC_REFERENCE_PACKAGE);
        tenx_with_build_notes["provenance"]["build_notes"] = json!("added eGFP");

        let mut custom_without_build_notes = custom_test_reference_package();
        custom_without_build_notes["provenance"]["build_notes"] = Value::Null;

        let mut custom_without_source_urls = custom_test_reference_package();
        custom_without_source_urls["provenance"]["source_urls"] = json!([]);

        let mut provenance_outside_its_key = renamed_test_reference_package(ARC_REFERENCE_PACKAGE);
        provenance_outside_its_key["build_notes"] = json!("added eGFP");

        for new in [
            tenx_without_download_url,
            tenx_with_build_notes,
            custom_without_build_notes,
            custom_without_source_urls,
            provenance_outside_its_key,
        ] {
            serde_json::from_value::<NewReferencePackage>(new).unwrap_err();
        }
    }
}
