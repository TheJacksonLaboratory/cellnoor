use url::Url;

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "Url"))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(with = "String"))]
pub struct AbsoluteUrl(Url);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("expected an http, https or ftp URL, but the scheme is {scheme}")]
pub struct UnsupportedScheme {
    scheme: String,
}

impl TryFrom<Url> for AbsoluteUrl {
    type Error = UnsupportedScheme;

    fn try_from(url: Url) -> Result<Self, Self::Error> {
        if !["http", "https", "ftp"].contains(&url.scheme()) {
            return Err(UnsupportedScheme {
                scheme: url.scheme().to_owned(),
            });
        }

        Ok(Self(url))
    }
}

impl AsRef<str> for AbsoluteUrl {
    fn as_ref(&self) -> &str {
        self.0.as_str()
    }
}

#[cfg(feature = "postgres-types")]
impl<'a> postgres_types::FromSql<'a> for AbsoluteUrl {
    fn from_sql(
        ty: &postgres_types::Type,
        raw: &'a [u8],
    ) -> Result<Self, Box<dyn std::error::Error + Sync + Send>> {
        let url = Url::parse(<&str>::from_sql(ty, raw)?)?;

        Ok(Self::try_from(url)?)
    }

    fn accepts(ty: &postgres_types::Type) -> bool {
        <&str as postgres_types::FromSql>::accepts(ty)
    }
}

#[cfg(feature = "postgres-types")]
impl postgres_types::ToSql for AbsoluteUrl {
    postgres_types::to_sql_checked!();

    fn to_sql(
        &self,
        ty: &postgres_types::Type,
        out: &mut bytes::BytesMut,
    ) -> Result<postgres_types::IsNull, Box<dyn std::error::Error + Sync + Send>> {
        self.0.as_str().to_sql(ty, out)
    }

    fn accepts(ty: &postgres_types::Type) -> bool {
        <&str as postgres_types::ToSql>::accepts(ty)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "AbsoluteUrl"))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(with = "String"))]
#[cfg_attr(
    feature = "postgres-types",
    derive(postgres_types::FromSql, postgres_types::ToSql)
)]
#[cfg_attr(feature = "postgres-types", postgres(transparent))]
pub struct TenxGenomicsUrl(AbsoluteUrl);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{url} is not an https URL on 10xgenomics.com")]
pub struct NotTenxGenomicsUrl {
    url: Url,
}

impl TryFrom<AbsoluteUrl> for TenxGenomicsUrl {
    type Error = NotTenxGenomicsUrl;

    fn try_from(AbsoluteUrl(url): AbsoluteUrl) -> Result<Self, Self::Error> {
        let is_tenx_genomics_url = url.scheme() == "https"
            && url.domain().is_some_and(|domain| {
                domain == "10xgenomics.com" || domain.ends_with(".10xgenomics.com")
            });

        if !is_tenx_genomics_url {
            return Err(NotTenxGenomicsUrl { url });
        }

        Ok(Self(AbsoluteUrl(url)))
    }
}

impl AsRef<Url> for TenxGenomicsUrl {
    fn as_ref(&self) -> &Url {
        &self.0.0
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use url::Url;

    use super::{AbsoluteUrl, TenxGenomicsUrl, UnsupportedScheme};

    fn parse(url: &str) -> Result<AbsoluteUrl, UnsupportedScheme> {
        AbsoluteUrl::try_from(Url::parse(url).unwrap())
    }

    #[test]
    fn only_https_urls_on_10x_genomics_are_10x_genomics_urls() {
        for url in [
            "https://cf.10xgenomics.com/supp/cell-exp/probeset/Chromium_Human_Transcriptome_Probe_Set_v2.0.0_GRCh38-2024-A.csv",
            "https://10xgenomics.com/probe-set.csv",
        ] {
            TenxGenomicsUrl::try_from(parse(url).unwrap()).unwrap();
        }

        for url in [
            "http://cf.10xgenomics.com/probe-set.csv",
            "https://evil10xgenomics.com/probe-set.csv",
            "https://10xgenomics.com.evil.com/probe-set.csv",
            "https://localhost/probe-set.csv",
            "https://127.0.0.1/probe-set.csv",
        ] {
            assert!(
                TenxGenomicsUrl::try_from(parse(url).unwrap()).is_err(),
                "{url}"
            );
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn paths_are_not_urls() {
        for path in [
            "Homo_sapiens.GRCh38.dna.primary_assembly.fa",
            "/mnt/deck/1/public_data/refdata-gex-GRCh38-2024-A",
        ] {
            serde_json::from_value::<AbsoluteUrl>(path.into()).unwrap_err();
        }
    }

    #[test]
    fn only_http_https_and_ftp_are_allowed() {
        for url in [
            "http://ftp.ensembl.org/pub/release-109/",
            "https://www.ncbi.nlm.nih.gov/datasets/genome/GCA_049354715.1/",
            "ftp://ftp.ensembl.org/pub/release-93/",
        ] {
            parse(url).unwrap();
        }

        for url in ["javascript:alert(1)", "file:///etc/passwd"] {
            assert_matches!(parse(url), Err(UnsupportedScheme { .. }));
        }
    }
}
