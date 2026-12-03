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
            on reference_package.id = dataset_reference_package.reference_package_id
        where dataset_reference_package.dataset_id = (chromium_dataset).id
        order by reference_package.name
    ) as reference_packages,
    (
        select probe_set from probe_set
        where probe_set.id = (chromium_dataset).probe_set_id
    ) as probe_set,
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
