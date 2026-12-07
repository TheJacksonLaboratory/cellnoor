select
    exists(
        select 1
        from chromium_dataset as cds
        left join chromium_dataset_reference_package as ds_rp on cds.id = ds_rp.dataset_id
        left join reference_package as rfp on ds_rp.reference_package_name = rfp.name
        where cds.id = $1 and cds.pipeline_name in ('cellranger-arc', 'cellranger-atac') and rfp.motifs_url is null
    );
