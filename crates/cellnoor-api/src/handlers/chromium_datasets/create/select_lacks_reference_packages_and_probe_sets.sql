select
    predesigned_probe_set_name is null
    and not exists (
        select 1 from chromium_dataset_reference_package
        where dataset_id = chromium_dataset.id
    )
from chromium_dataset
where id = $1;
