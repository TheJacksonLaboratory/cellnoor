#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "String"))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(with = "String"))]
#[cfg_attr(
    feature = "postgres-types",
    derive(postgres_types::FromSql, postgres_types::ToSql)
)]
#[cfg_attr(feature = "postgres-types", postgres(transparent))]
pub struct AbsoluteUrl(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Parse(#[from] url::ParseError),
    #[error("expected an http, https or ftp URL, but the scheme is {scheme}")]
    Scheme { scheme: String },
}

impl TryFrom<String> for AbsoluteUrl {
    type Error = Error;

    fn try_from(url: String) -> Result<Self, Self::Error> {
        let url = url::Url::parse(&url)?;

        if !["http", "https", "ftp"].contains(&url.scheme()) {
            return Err(Error::Scheme {
                scheme: url.scheme().to_owned(),
            });
        }

        Ok(Self(url.into()))
    }
}

impl AsRef<str> for AbsoluteUrl {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::{AbsoluteUrl, Error};

    #[test]
    fn paths_are_not_urls() {
        for path in [
            "Homo_sapiens.GRCh38.dna.primary_assembly.fa",
            "/mnt/deck/1/public_data/refdata-gex-GRCh38-2024-A",
        ] {
            assert_matches!(AbsoluteUrl::try_from(path.to_owned()), Err(Error::Parse(_)));
        }
    }

    #[test]
    fn only_http_https_and_ftp_are_allowed() {
        for url in [
            "http://ftp.ensembl.org/pub/release-109/",
            "https://www.ncbi.nlm.nih.gov/datasets/genome/GCA_049354715.1/",
            "ftp://ftp.ensembl.org/pub/release-93/",
        ] {
            AbsoluteUrl::try_from(url.to_owned()).unwrap();
        }

        for url in ["javascript:alert(1)", "file:///etc/passwd"] {
            assert_matches!(
                AbsoluteUrl::try_from(url.to_owned()),
                Err(Error::Scheme { .. })
            );
        }
    }
}
