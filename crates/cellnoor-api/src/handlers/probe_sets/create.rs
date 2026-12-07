use std::{collections::HashMap, str::FromStr};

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
    absolute_url::{AbsoluteUrl, TenxGenomicsUrl},
    nonempty::NonemptyString,
    probe_set::{
        CustomProbeSet, CustomProbeSetHeader, NewPredesignedProbeSet, PredesignedProbeSet,
        PredesignedProbeSetHeader, ProbeSetHeader,
    },
};
use reqwest::redirect::Policy;
use serde::Deserialize;

use crate::{
    auth::AuthUser,
    db::{self, DbError, FieldValues, Insert, Sql},
    error::error_response,
    handlers::specific_error_inferred_early_responses,
    state::AppState,
};

#[derive(Debug, Clone, thiserror::Error, serde::Serialize, schemars::JsonSchema, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InvalidProbeSetHeader {
    #[error("probe set header is missing a nonempty \"#{key}=\" line")]
    MissingKey { key: &'static str },
    #[error("this endpoint does not accept probe sets with \"#panel_type={found}\"")]
    WrongPanelType { found: String },
}

#[derive(Debug, Clone, thiserror::Error, serde::Serialize, schemars::JsonSchema, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CreatePredesignedProbeSetError {
    #[error("failed to download the probe set: {message}")]
    DownloadFailed { message: String },
    #[serde(untagged)]
    #[error(transparent)]
    InvalidHeader(#[from] InvalidProbeSetHeader),
    #[serde(untagged)]
    #[error(transparent)]
    Db(#[from] DbError),
}

impl IntoResponse for CreatePredesignedProbeSetError {
    fn into_response(self) -> Response {
        let status = match &self {
            Self::DownloadFailed { .. } | Self::InvalidHeader(_) => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
            Self::Db(e) => e.status(),
        };

        error_response(status, self)
    }
}

impl OperationOutput for CreatePredesignedProbeSetError {
    type Inner = Self;

    fn inferred_responses(
        ctx: &mut GenContext,
        operation: &mut Operation,
    ) -> Vec<(Option<OpenApiStatusCode>, OpenApiResponse)> {
        specific_error_inferred_early_responses::<Self>(ctx, operation)
    }
}

#[derive(Debug, Clone, thiserror::Error, serde::Serialize, schemars::JsonSchema, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CreateCustomProbeSetError {
    #[error("failed to parse CSV")]
    InvalidCsv,
    #[serde(untagged)]
    #[error(transparent)]
    InvalidHeader(#[from] InvalidProbeSetHeader),
    #[serde(untagged)]
    #[error(transparent)]
    Db(#[from] DbError),
}

impl IntoResponse for CreateCustomProbeSetError {
    fn into_response(self) -> Response {
        let status = match &self {
            Self::InvalidCsv | Self::InvalidHeader(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Db(e) => e.status(),
        };

        error_response(status, self)
    }
}

impl OperationOutput for CreateCustomProbeSetError {
    type Inner = Self;

    fn inferred_responses(
        ctx: &mut GenContext,
        operation: &mut Operation,
    ) -> Vec<(Option<OpenApiStatusCode>, OpenApiResponse)> {
        specific_error_inferred_early_responses::<Self>(ctx, operation)
    }
}

pub async fn create_predesigned_probe_set(
    State(state): State<AppState>,
    user: AuthUser,
    crate::extract::JsonExtractor(NewPredesignedProbeSet { download_url }): crate::extract::JsonExtractor<NewPredesignedProbeSet>,
) -> Result<Json<PredesignedProbeSet>, CreatePredesignedProbeSetError> {
    let csv = download(&download_url).await.map_err(|e| {
        CreatePredesignedProbeSetError::DownloadFailed {
            message: e.to_string(),
        }
    })?;

    let new = NewPredesignedProbeSetRecord {
        header: parse_header(&csv)?,
        download_url,
    };

    Ok(state
        .in_transaction(user, async |tx| {
            insert_predesigned_probe_set(tx, &new).await
        })
        .await?)
}

pub async fn create_custom_probe_set(
    State(state): State<AppState>,
    user: AuthUser,
    csv: String,
) -> Result<Json<CustomProbeSet>, CreateCustomProbeSetError> {
    validate_csv(&csv)?;

    let new = NewCustomProbeSetRecord {
        header: parse_header(&csv)?,
        contents: csv,
    };

    Ok(state
        .in_transaction(user, async |tx| insert_custom_probe_set(tx, &new).await)
        .await?)
}

async fn download(url: &TenxGenomicsUrl) -> Result<String, reqwest::Error> {
    const MAX_REDIRECTS: usize = 10;

    let only_10x_genomics = Policy::custom(|attempt| {
        if attempt.previous().len() >= MAX_REDIRECTS {
            return attempt.error("too many redirects");
        }

        match AbsoluteUrl::try_from(attempt.url().clone()).map(TenxGenomicsUrl::try_from) {
            Ok(Ok(_)) => attempt.follow(),
            Ok(Err(e)) => attempt.error(e),
            Err(e) => attempt.error(e),
        }
    });

    reqwest::Client::builder()
        .redirect(only_10x_genomics)
        .build()?
        .get(url.as_ref().clone())
        .send()
        .await?
        .error_for_status()?
        .text()
        .await
}

fn parse_header<P: FromStr>(csv: &str) -> Result<ProbeSetHeader<P>, InvalidProbeSetHeader> {
    let header: HashMap<_, _> = csv
        .lines()
        .map_while(|line| line.strip_prefix('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim(), value.trim()))
        .collect();

    let required = |key| {
        header
            .get(key)
            .and_then(|v| NonemptyString::new((*v).to_owned()).ok())
            .ok_or(InvalidProbeSetHeader::MissingKey { key })
    };

    let panel_type = required("panel_type")?;

    Ok(ProbeSetHeader {
        panel_name: required("panel_name")?,
        panel_type: panel_type.as_ref().parse().map_err(|_| {
            InvalidProbeSetHeader::WrongPanelType {
                found: panel_type.into(),
            }
        })?,
        reference_genome: required("reference_genome")?,
        reference_version: required("reference_version")?,
        file_format: required("probe_set_file_format")?,
    })
}

pub(crate) struct NewPredesignedProbeSetRecord {
    header: PredesignedProbeSetHeader,
    download_url: TenxGenomicsUrl,
}

impl Relation for NewPredesignedProbeSetRecord {
    const NAME: &'static str = PredesignedProbeSet::NAME;
}

impl Insert for NewPredesignedProbeSetRecord {
    type Field = &'static str;

    fn fields(&self) -> FieldValues<'_, Self::Field> {
        let Self {
            header,
            download_url,
        } = self;

        vec![("header", header), ("download_url", download_url)]
    }
}

pub(crate) struct NewCustomProbeSetRecord {
    header: CustomProbeSetHeader,
    contents: String,
}

impl Relation for NewCustomProbeSetRecord {
    const NAME: &'static str = CustomProbeSet::NAME;
}

impl Insert for NewCustomProbeSetRecord {
    type Field = &'static str;

    fn fields(&self) -> FieldValues<'_, Self::Field> {
        let Self { header, contents } = self;

        vec![("header", header), ("contents", contents)]
    }
}

fn validate_csv(data: &str) -> Result<(), CreateCustomProbeSetError> {
    #[expect(unused)]
    #[derive(Deserialize)]
    struct ProbeSetRow<'a> {
        gene_id: &'a str,
        probe_seq: &'a str,
        probe_id: &'a str,
        included: &'a str,
        region: &'a str,
        gene_name: &'a str,
    }

    let mut reader = csv::ReaderBuilder::new()
        .comment(Some(b'#'))
        .from_reader(data.as_bytes());

    let invalid_csv = |_| CreateCustomProbeSetError::InvalidCsv;

    let headers = reader.headers().map_err(invalid_csv).cloned()?;

    for rec in reader.records() {
        let rec = rec.map_err(invalid_csv)?;

        if rec.deserialize::<ProbeSetRow<'_>>(Some(&headers)).is_err() {
            return Err(CreateCustomProbeSetError::InvalidCsv);
        }
    }

    Ok(())
}

pub(crate) async fn insert_predesigned_probe_set(
    tx: &db::Transaction<'_>,
    new: &NewPredesignedProbeSetRecord,
) -> Result<PredesignedProbeSet, DbError> {
    tx.insert(new).await?;

    tx.query_one_into(&Sql::new(
        "select predesigned_probe_set from predesigned_probe_set where name = \
         $1::case_insensitive_text",
        vec![&new.header.panel_name],
    ))
    .await
}

pub(crate) async fn insert_custom_probe_set(
    tx: &db::Transaction<'_>,
    new: &NewCustomProbeSetRecord,
) -> Result<CustomProbeSet, DbError> {
    tx.insert(new).await?;

    tx.query_one_into(&Sql::new(
        "select custom_probe_set from custom_probe_set where name = $1::case_insensitive_text",
        vec![&new.header.panel_name],
    ))
    .await
}

#[cfg(test)]
const TEST_DOWNLOAD_URL: &str = "https://cf.10xgenomics.com/supp/cell-exp/probeset/Chromium_Human_Transcriptome_Probe_Set_v2.0.0_GRCh38-2024-A.csv";

#[cfg(test)]
pub(crate) fn test_probe_set_csv(panel_name: &str, panel_type: &str) -> String {
    format!(
        "#probe_set_file_format=3.0
#panel_name={panel_name}
#panel_type={panel_type}
#reference_genome=GRCh38
#reference_version=2024-A
gene_id,probe_seq,probe_id,included,region,gene_name
"
    )
}

#[cfg(test)]
impl NewPredesignedProbeSetRecord {
    pub(crate) fn from_test_csv(csv: &str) -> Self {
        Self {
            header: parse_header(csv).unwrap(),
            download_url: serde_json::from_value(TEST_DOWNLOAD_URL.into()).unwrap(),
        }
    }
}

#[cfg(test)]
impl NewCustomProbeSetRecord {
    pub(crate) fn from_test_csv(csv: &str) -> Self {
        Self {
            header: parse_header(csv).unwrap(),
            contents: csv.to_owned(),
        }
    }
}

#[cfg(test)]
pub(crate) async fn insert_test_predesigned_probe_set(
    tx: &db::Transaction<'_>,
) -> Result<PredesignedProbeSet, DbError> {
    insert_predesigned_probe_set(
        tx,
        &NewPredesignedProbeSetRecord::from_test_csv(&test_probe_set_csv(
            &uuid::Uuid::new_v4().to_string(),
            "predesigned",
        )),
    )
    .await
}

#[cfg(test)]
pub(crate) async fn insert_test_custom_probe_set(
    tx: &db::Transaction<'_>,
) -> Result<CustomProbeSet, DbError> {
    insert_custom_probe_set(
        tx,
        &NewCustomProbeSetRecord::from_test_csv(&test_probe_set_csv(
            &uuid::Uuid::new_v4().to_string(),
            "custom",
        )),
    )
    .await
}

#[cfg(test)]
mod tests {
    use cellnoor_types::probe_set::{CustomPanelType, PredesignedPanelType};
    use pretty_assertions::assert_eq;

    use super::{
        InvalidProbeSetHeader, insert_test_custom_probe_set, insert_test_predesigned_probe_set,
        parse_header, test_probe_set_csv, validate_csv,
    };
    use crate::state::dev_util::db_client_as_admin;

    #[test]
    fn header_is_parsed() {
        let header =
            parse_header::<PredesignedPanelType>(&test_probe_set_csv("panel", "predesigned"))
                .unwrap();

        assert_eq!(header.panel_name.as_ref(), "panel");
        assert_eq!(header.panel_type, PredesignedPanelType::Predesigned);
        assert_eq!(header.reference_genome.as_ref(), "GRCh38");
        assert_eq!(header.reference_version.as_ref(), "2024-A");
        assert_eq!(header.file_format.as_ref(), "3.0");
    }

    #[test]
    fn missing_header_key_fails() {
        let csv =
            test_probe_set_csv("panel", "predesigned").replace("#reference_genome=GRCh38\n", "");

        assert_eq!(
            parse_header::<PredesignedPanelType>(&csv).err(),
            Some(InvalidProbeSetHeader::MissingKey {
                key: "reference_genome"
            })
        );
    }

    #[test]
    fn header_ends_at_first_row_without_hash() {
        let csv = test_probe_set_csv("panel", "predesigned")
            .replace("#panel_type=predesigned\n", "")
            + "#panel_type=predesigned\n";

        assert_eq!(
            parse_header::<PredesignedPanelType>(&csv).err(),
            Some(InvalidProbeSetHeader::MissingKey { key: "panel_type" })
        );
    }

    #[test]
    fn panel_type_must_match() {
        assert_eq!(
            parse_header::<PredesignedPanelType>(&test_probe_set_csv("panel", "custom")).err(),
            Some(InvalidProbeSetHeader::WrongPanelType {
                found: "custom".to_owned()
            })
        );
        assert_eq!(
            parse_header::<CustomPanelType>(&test_probe_set_csv("panel", "predesigned")).err(),
            Some(InvalidProbeSetHeader::WrongPanelType {
                found: "predesigned".to_owned()
            })
        );
    }

    #[test]
    fn rows_with_the_probe_set_columns_are_valid() {
        let csv = test_probe_set_csv("panel", "custom")
            + "ENSG00000000003,AAGGTCCAAAGTTCGTGTTTAAGTCAGGAACAACTTGGCCAAGAGGAAACC,\
               ENSG00000000003|TSPAN6|8eab823,TRUE,unspliced,TSPAN6\n";

        validate_csv(&csv).unwrap();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let predesigned = insert_test_predesigned_probe_set(&tx).await.unwrap();
        let custom = insert_test_custom_probe_set(&tx).await.unwrap();

        assert_eq!(
            predesigned.header.panel_type,
            PredesignedPanelType::Predesigned
        );
        assert_eq!(custom.header.panel_type, CustomPanelType::Custom);
        assert_eq!(
            custom.contents,
            test_probe_set_csv(custom.header.panel_name.as_ref(), "custom")
        );
    }
}
