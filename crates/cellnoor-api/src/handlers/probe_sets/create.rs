use std::collections::HashMap;

use aide::{
    OperationOutput,
    generate::GenContext,
    openapi::{Operation, Response as OpenApiResponse, StatusCode as OpenApiStatusCode},
};
use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use cellnoor_types::{
    Relation, absolute_url::AbsoluteUrl, nonempty::NonemptyString, probe_set::ProbeSet,
};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{self, DbError, FieldValues, Insert, Sql},
    error::error_response,
    handlers::specific_error_inferred_early_responses,
    state::AppState,
};

#[derive(
    Debug, Clone, Copy, thiserror::Error, serde::Serialize, schemars::JsonSchema, PartialEq, Eq,
)]
#[error("probe set header is missing a nonempty \"#{key}=\" line")]
pub struct MissingHeaderKey {
    key: &'static str,
}

#[derive(Debug, Clone, thiserror::Error, serde::Serialize, schemars::JsonSchema, PartialEq, Eq)]
#[error("a probe set with panel_type \"{panel_type}\" needs {required} and not {forbidden}")]
pub struct WrongProvenance {
    panel_type: String,
    required: &'static str,
    forbidden: &'static str,
}

#[derive(Debug, Clone, thiserror::Error, serde::Serialize, schemars::JsonSchema, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProbeSetError {
    #[error(transparent)]
    MissingHeaderKey(#[from] MissingHeaderKey),
    #[error(transparent)]
    WrongProvenance(#[from] WrongProvenance),
    #[serde(untagged)]
    #[error(transparent)]
    Db(#[from] DbError),
}

impl IntoResponse for ProbeSetError {
    fn into_response(self) -> Response {
        let status = match &self {
            Self::MissingHeaderKey(_) | Self::WrongProvenance(_) => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
            Self::Db(e) => e.status(),
        };

        error_response(status, self)
    }
}

impl OperationOutput for ProbeSetError {
    type Inner = Self;

    fn inferred_responses(
        ctx: &mut GenContext,
        operation: &mut Operation,
    ) -> Vec<(Option<OpenApiStatusCode>, OpenApiResponse)> {
        specific_error_inferred_early_responses::<Self>(ctx, operation)
    }
}

#[derive(Debug, Clone, serde::Deserialize, schemars::JsonSchema)]
pub struct ProbeSetProvenanceQuery {
    download_url: Option<AbsoluteUrl>,
    build_notes: Option<NonemptyString>,
}

pub async fn create_probe_set(
    State(state): State<AppState>,
    user: AuthUser,
    Query(provenance): Query<ProbeSetProvenanceQuery>,
    csv: String,
) -> Result<Json<ProbeSet>, ProbeSetError> {
    let header = ProbeSetHeader::from_csv(&csv)?;
    let new = NewProbeSet::new(header, provenance)?;

    Ok(state
        .in_transaction(user, async |tx| insert_probe_set(tx, &new).await)
        .await?)
}

struct ProbeSetHeader {
    panel_name: NonemptyString,
    panel_type: NonemptyString,
    reference_genome: NonemptyString,
    reference_version: Option<NonemptyString>,
    file_format: NonemptyString,
}

impl ProbeSetHeader {
    fn from_csv(csv: &str) -> Result<Self, MissingHeaderKey> {
        let header: HashMap<_, _> = csv
            .lines()
            .map_while(|line| line.strip_prefix('#'))
            .filter_map(|line| line.split_once('='))
            .map(|(key, value)| (key.trim(), value.trim()))
            .collect();

        let optional = |key| {
            header
                .get(key)
                .and_then(|value| NonemptyString::new((*value).to_owned()).ok())
        };
        let required = |key| optional(key).ok_or(MissingHeaderKey { key });

        Ok(Self {
            panel_name: required("panel_name")?,
            panel_type: required("panel_type")?,
            reference_genome: required("reference_genome")?,
            reference_version: optional("reference_version"),
            file_format: required("probe_set_file_format")?,
        })
    }
}

enum ProbeSetProvenance {
    TenxGenomics { download_url: AbsoluteUrl },
    Custom { build_notes: NonemptyString },
}

pub(crate) struct NewProbeSet {
    header: ProbeSetHeader,
    provenance: ProbeSetProvenance,
}

impl NewProbeSet {
    // 10x Genomics sets "#panel_type=predesigned" in the probe sets it provides
    fn new(
        header: ProbeSetHeader,
        ProbeSetProvenanceQuery {
            download_url,
            build_notes,
        }: ProbeSetProvenanceQuery,
    ) -> Result<Self, WrongProvenance> {
        let is_predesigned = header
            .panel_type
            .as_ref()
            .eq_ignore_ascii_case("predesigned");

        let provenance = match (is_predesigned, download_url, build_notes) {
            (true, Some(download_url), None) => ProbeSetProvenance::TenxGenomics { download_url },
            (false, None, Some(build_notes)) => ProbeSetProvenance::Custom { build_notes },
            (is_predesigned, ..) => {
                let (required, forbidden) = if is_predesigned {
                    ("download_url", "build_notes")
                } else {
                    ("build_notes", "download_url")
                };

                return Err(WrongProvenance {
                    panel_type: header.panel_type.into(),
                    required,
                    forbidden,
                });
            }
        };

        Ok(Self { header, provenance })
    }

    #[cfg(test)]
    pub(crate) fn from_test_csv(csv: &str) -> Self {
        Self::new(
            ProbeSetHeader::from_csv(csv).unwrap(),
            ProbeSetProvenanceQuery {
                download_url: Some(AbsoluteUrl::try_from(TEST_DOWNLOAD_URL.to_owned()).unwrap()),
                build_notes: None,
            },
        )
        .unwrap()
    }
}

pub(crate) async fn insert_probe_set(
    tx: &db::Transaction<'_>,
    new: &NewProbeSet,
) -> Result<ProbeSet, DbError> {
    let id = tx.insert_returning_id(new).await?;

    select_probe_set_by_id(tx, id).await
}

async fn select_probe_set_by_id(tx: &db::Transaction<'_>, id: Uuid) -> Result<ProbeSet, DbError> {
    tx.query_one_into(&Sql::new(
        "select probe_set from probe_set where id = $1",
        vec![&id],
    ))
    .await
}

impl Relation for NewProbeSet {
    const NAME: &'static str = "probe_set";
}

impl Insert for NewProbeSet {
    type Field = &'static str;

    fn fields(&self) -> FieldValues<'_, Self::Field> {
        let Self {
            header:
                ProbeSetHeader {
                    panel_name,
                    panel_type,
                    reference_genome,
                    reference_version,
                    file_format,
                },
            provenance,
        } = self;

        let mut fields: FieldValues<'_, Self::Field> = vec![
            ("panel_name", panel_name),
            ("panel_type", panel_type),
            ("reference_genome", reference_genome),
            ("reference_version", reference_version),
            ("file_format", file_format),
        ];

        match provenance {
            ProbeSetProvenance::TenxGenomics { download_url } => {
                fields.push(("download_url", download_url));
            }
            ProbeSetProvenance::Custom { build_notes } => {
                fields.push(("build_notes", build_notes));
            }
        }

        fields
    }
}

#[cfg(test)]
const TEST_DOWNLOAD_URL: &str = "https://cf.10xgenomics.com/supp/cell-exp/probeset/Chromium_Human_Transcriptome_Probe_Set_v2.0.0_GRCh38-2024-A.csv";

#[cfg(test)]
pub(crate) fn test_probe_set_csv(panel_name: &str) -> String {
    format!(
        "#probe_set_file_format=3.0
#panel_name={panel_name}
#panel_type=predesigned
#reference_genome=GRCh38
#reference_version=2024-A
gene_id,probe_seq,probe_id,included,region,gene_name
"
    )
}

#[cfg(test)]
pub(crate) async fn insert_test_probe_set(tx: &db::Transaction<'_>) -> Result<ProbeSet, DbError> {
    use crate::state::dev_util::ToNonemptyString;

    let panel_name = "Chromium Human Transcriptome Probe Set v2.0.0".to_nonempty_string();

    tx.lock_table("probe_set").await?;

    let existing: Vec<ProbeSet> = tx
        .query_into(&Sql::new(
            "select probe_set from probe_set where panel_name = $1::case_insensitive_text",
            vec![&panel_name],
        ))
        .await?;

    if let Some(probe_set) = existing.into_iter().next() {
        return Ok(probe_set);
    }

    insert_probe_set(
        tx,
        &NewProbeSet::from_test_csv(&test_probe_set_csv(panel_name.as_ref())),
    )
    .await
}

#[cfg(test)]
mod tests {
    use cellnoor_types::absolute_url::AbsoluteUrl;
    use pretty_assertions::assert_eq;

    use super::{
        MissingHeaderKey, NewProbeSet, ProbeSetHeader, ProbeSetProvenanceQuery, TEST_DOWNLOAD_URL,
        insert_probe_set, insert_test_probe_set, test_probe_set_csv,
    };
    use crate::state::dev_util::{ToNonemptyString, db_client_as_admin};

    #[test]
    fn header_is_parsed() {
        let header = ProbeSetHeader::from_csv(&test_probe_set_csv("panel")).unwrap();

        assert_eq!(header.panel_name.as_ref(), "panel");
        assert_eq!(header.panel_type.as_ref(), "predesigned");
        assert_eq!(header.reference_genome.as_ref(), "GRCh38");
        assert_eq!(header.reference_version.unwrap().as_ref(), "2024-A");
        assert_eq!(header.file_format.as_ref(), "3.0");
    }

    #[test]
    fn missing_header_key_fails() {
        let csv = test_probe_set_csv("panel").replace("#reference_genome=GRCh38\n", "");

        assert_eq!(
            ProbeSetHeader::from_csv(&csv).err(),
            Some(MissingHeaderKey {
                key: "reference_genome"
            })
        );
    }

    #[test]
    fn header_ends_at_first_row_without_hash() {
        let csv = test_probe_set_csv("panel").replace("#panel_type=predesigned\n", "")
            + "#panel_type=predesigned\n";

        assert_eq!(
            ProbeSetHeader::from_csv(&csv).err(),
            Some(MissingHeaderKey { key: "panel_type" })
        );
    }

    fn provenance(download_url: bool, build_notes: bool) -> ProbeSetProvenanceQuery {
        ProbeSetProvenanceQuery {
            download_url: download_url
                .then(|| AbsoluteUrl::try_from(TEST_DOWNLOAD_URL.to_owned()).unwrap()),
            build_notes: build_notes.then(|| "added probes for eGFP".to_nonempty_string()),
        }
    }

    #[test]
    fn provenance_must_match_panel_type() {
        let predesigned = test_probe_set_csv("panel");
        let custom = predesigned.replace("#panel_type=predesigned", "#panel_type=custom");

        let new = |csv: &str, download_url, build_notes| {
            NewProbeSet::new(
                ProbeSetHeader::from_csv(csv).unwrap(),
                provenance(download_url, build_notes),
            )
        };

        assert!(new(&predesigned, true, false).is_ok());
        assert!(new(&custom, false, true).is_ok());

        for (csv, download_url, build_notes) in [
            (&predesigned, false, false),
            (&predesigned, false, true),
            (&predesigned, true, true),
            (&custom, false, false),
            (&custom, true, false),
            (&custom, true, true),
        ] {
            assert!(
                new(csv, download_url, build_notes).is_err(),
                "{download_url} {build_notes}"
            );
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn insert() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        insert_test_probe_set(&tx).await.unwrap();

        let custom = test_probe_set_csv(&uuid::Uuid::new_v4().to_string())
            .replace("#panel_type=predesigned", "#panel_type=custom");
        let custom = NewProbeSet::new(
            ProbeSetHeader::from_csv(&custom).unwrap(),
            provenance(false, true),
        )
        .unwrap();

        let inserted = insert_probe_set(&tx, &custom).await.unwrap();

        assert_eq!(
            inserted.build_notes.as_ref().map(AsRef::as_ref),
            Some("added probes for eGFP")
        );
        assert_eq!(inserted.download_url, None);
    }
}
