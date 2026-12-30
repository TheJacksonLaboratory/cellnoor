select
    (chromium_dataset).id as id,
    (chromium_dataset).name as name,
    (chromium_dataset).delivered_at as delivered_at,
    (tenx_assay).name as assay_name,
    (tenx_assay).sample_multiplexing as assay_sample_multiplexing,
    -- All specimens in a dataset share the same species and project
    any_value(((specimen).species).species) as species,
    any_value((specimen).project_id) as project_id,
    array_agg(distinct(specimen).name) as specimen_names,
    array_agg(distinct (specimen).tissue) as specimen_tissues
from chromium_dataset_to_specimen
/* {where} */
group by chromium_dataset, tenx_assay
