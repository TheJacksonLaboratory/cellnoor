-- We changed the Rust type of the `Grouped By` key in cellranger multi metrics, so empty strings will no longer parse.
-- As such, we just delete them for reupload.
delete from chromium_dataset_raw_file as raw using chromium_dataset_parsed_file as par
where raw.dataset_id = par.dataset_id and raw.path = par.path and par.data ->> 'format' = 'transposed_csv';
