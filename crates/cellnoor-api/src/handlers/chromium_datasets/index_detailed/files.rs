use std::collections::{BTreeMap, HashMap};

use cellnoor_types::{
    chromium_dataset::{
        ChromiumDatasetDetailedLinks, ChromiumDatasetParsedFileData,
        ChromiumDatasetParsedFileRecord,
    },
    file_tree::{FileTreeNode, FileTreeNodeKind},
    id::Id,
    nonempty::NonemptyString,
};

use crate::handlers::chromium_datasets::index_compact::chromium_dataset_links;

#[derive(Debug, Clone, postgres_types::FromSql)]
#[postgres(name = "chromium_dataset_raw_file")]
pub(super) struct RawFileRecord {
    dataset_id: Id,
    pub(super) path: NonemptyString,
    sha256_hash: Vec<u8>,
}

pub(super) fn create_file_tree(
    raw_files: &[RawFileRecord],
    parsed_files: Vec<ChromiumDatasetParsedFileRecord>,
) -> Vec<FileTreeNode<ChromiumDatasetParsedFileData>> {
    let mut parsed_files: HashMap<_, _> = parsed_files
        .into_iter()
        .map(|f| (f.path, f.data.0))
        .collect();

    let mut root = Directory::default();

    for RawFileRecord {
        dataset_id,
        path,
        sha256_hash,
    } in raw_files
    {
        let path_str: &str = path.as_ref();
        let file_name = path_str.rsplit_once('/').map_or(path_str, |(_, name)| name);

        root.parent_directory_of(path_str).files.push(FileTreeNode {
            path: path.to_string(),
            name: file_name.to_owned(),
            kind: FileTreeNodeKind::File {
                raw_file_link: file_path_to_link(*dataset_id, path),
                parsed_contents: parsed_files.remove(path),
                sha256_hash: sha256_hash.clone(),
            },
        });
    }

    root.into_nodes()
}

#[derive(Default)]
struct Directory {
    path: String,
    // BTreeMap to maintain order
    subdirectories: BTreeMap<String, Directory>,
    files: Vec<FileTreeNode<ChromiumDatasetParsedFileData>>,
}

impl Directory {
    fn new(path: String) -> Self {
        Self {
            path,
            subdirectories: BTreeMap::new(),
            files: Vec::with_capacity(4),
        }
    }

    fn parent_directory_of(&mut self, path: &str) -> &mut Self {
        let mut directory = self;
        let mut name_start = 0;

        for (slash_idx, _) in path.match_indices('/') {
            directory = directory
                .subdirectories
                .entry(path[name_start..slash_idx].to_owned())
                .or_insert_with(|| Self::new(path[..slash_idx].to_owned()));
            name_start = slash_idx + 1;
        }

        directory
    }

    fn into_nodes(self) -> Vec<FileTreeNode<ChromiumDatasetParsedFileData>> {
        let Self {
            path: _,
            subdirectories,
            mut files,
        } = self;

        files.sort_by(|a, b| a.name.cmp(&b.name));

        subdirectories
            .into_iter()
            .map(|(name, mut directory)| FileTreeNode {
                path: std::mem::take(&mut directory.path),
                name,
                kind: FileTreeNodeKind::Directory {
                    children: directory.into_nodes(),
                },
            })
            .chain(files)
            .collect()
    }
}

pub(super) fn chromium_dataset_detailed_links(
    id: Id,
    raw_files: &[RawFileRecord],
) -> ChromiumDatasetDetailedLinks {
    ChromiumDatasetDetailedLinks {
        simple: chromium_dataset_links(id),
        file_dir: dataset_id_to_file_dir(id),
        raw_files: raw_files
            .iter()
            .map(|p| file_path_to_link(id, &p.path))
            .collect(),
    }
}

fn dataset_id_to_file_dir(dataset_id: Id) -> String {
    format!("/files/chromium-datasets/{dataset_id}")
}

fn file_path_to_link(dataset_id: Id, path: &NonemptyString) -> String {
    format!("{}/{path}", dataset_id_to_file_dir(dataset_id))
}

#[cfg(test)]
mod tests {
    use cellnoor_types::{
        chromium_dataset::{ChromiumDatasetParsedFileData, ChromiumDatasetParsedFileRecord},
        file_tree::{FileTreeNode, FileTreeNodeKind},
        id::Id,
    };
    use csvranger::TenxCsvValue;
    use postgres_types::Json;
    use pretty_assertions::assert_eq;
    use uuid::Uuid;

    use super::{RawFileRecord, create_file_tree};
    use crate::state::dev_util::ToNonemptyString;

    #[test]
    fn file_tree() {
        let dataset_id = Id { id: Uuid::nil() };

        let parsed_file_data = ChromiumDatasetParsedFileData::StandardCsv {
            columns: vec!["field".to_owned()],
            data: vec![
                [("field".to_owned(), TenxCsvValue::I64(0))]
                    .into_iter()
                    .collect(),
            ],
        };

        let file = |full_path: &str, parsed_contents| FileTreeNode {
            path: full_path.to_owned(),
            name: full_path.split('/').next_back().map(str::to_owned).unwrap(),
            kind: FileTreeNodeKind::File {
                raw_file_link: format!("/files/chromium-datasets/{dataset_id}/{full_path}"),
                parsed_contents,
                sha256_hash: vec![],
            },
        };
        let dir = |full_path: &str, children| FileTreeNode {
            path: full_path.to_owned(),
            name: full_path
                .rsplit_once('/')
                .map_or(full_path, |(_, p)| p)
                .to_owned(),
            kind: FileTreeNodeKind::Directory { children },
        };

        let expected = [
            dir(
                "per_sample_outs",
                vec![
                    dir(
                        "per_sample_outs/sample1",
                        vec![file(
                            "per_sample_outs/sample1/metrics_summary.csv",
                            Some(parsed_file_data.clone()),
                        )],
                    ),
                    dir(
                        "per_sample_outs/sample2",
                        vec![
                            file(
                                "per_sample_outs/sample2/metrics_summary.csv",
                                Some(parsed_file_data.clone()),
                            ),
                            file("per_sample_outs/sample2/web_summary.html", None),
                        ],
                    ),
                ],
            ),
            file("qc_report.html", None),
        ];

        // These paths are intentionally misordered so that we get check that
        // the output is correctly sorted
        let paths = [
            "qc_report.html",
            "per_sample_outs/sample2/web_summary.html",
            "per_sample_outs/sample2/metrics_summary.csv",
            "per_sample_outs/sample1/metrics_summary.csv",
        ]
        .map(|p| RawFileRecord {
            dataset_id,
            path: p.to_nonempty_string(),
            sha256_hash: vec![],
        });

        assert_eq!(
            create_file_tree(
                &paths,
                vec![
                    ChromiumDatasetParsedFileRecord {
                        dataset_id: *dataset_id,
                        path: "per_sample_outs/sample1/metrics_summary.csv".to_nonempty_string(),
                        data: Json(parsed_file_data.clone())
                    },
                    ChromiumDatasetParsedFileRecord {
                        dataset_id: *dataset_id,
                        path: "per_sample_outs/sample2/metrics_summary.csv".to_nonempty_string(),
                        data: Json(parsed_file_data)
                    }
                ]
            ),
            expected
        );
    }
}
