select
    chromium_dataset,
    tenx_assay as assay,
    chromium_run,
    array_agg(distinct(
        specimen, multiplexing_tag, ocm_barcode_id
    )::tagged_specimen) as specimens,
    array_agg(distinct library) as libraries,
    array(
        select reference_package from reference_package
        inner join chromium_dataset_reference_package as dataset_reference_package
            on reference_package.name = dataset_reference_package.reference_package_name
        where dataset_reference_package.dataset_id = (chromium_dataset).id
        order by reference_package.name
    ) as reference_packages,
    (
        select header from predesigned_probe_set
        where name = (chromium_dataset).predesigned_probe_set_name)
        as predesigned_probe_set,
    (
        select header from custom_probe_set
        where name = (chromium_dataset).custom_probe_set_name
    ) as custom_probe_set,
    -- TODO: sort these by path
    array(
        select chromium_dataset_raw_file from chromium_dataset_raw_file
        where dataset_id = (chromium_dataset).id
    ) as raw_files,
    -- TODO: sort these by path
    array(
        select chromium_dataset_parsed_file from chromium_dataset_parsed_file
        where dataset_id = (chromium_dataset).id
    ) as parsed_files
from chromium_dataset_to_specimen
/* {where} */
group by chromium_dataset, assay, chromium_run
