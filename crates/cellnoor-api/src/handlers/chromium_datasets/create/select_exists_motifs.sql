select
    exists(
        select 1
        from chromium_dataset
        inner join chromium_dataset_reference_package on chromium_dataset.id = dataset_id
        inner join reference_package on reference_package_id = reference_package.id
        where chromium_dataset.id = $1 and pipeline_name in ('cellranger-arc', 'cellranger-atac') and motifs_url is null
    );
