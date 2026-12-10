-- All specimens in a library share the same species and project
select
    (library).id as id,
    (library).readable_id as readable_id,
    (library).prepared_at as prepared_at,
    (cdna).library_type as library_type,
    any_value(((specimen).species).species) as species,
    any_value((specimen).project_id) as project_id,
    array_agg(distinct(specimen).name) as specimen_names
from chromium_library_to_specimen
/* {where} */
group by library, (cdna).library_type
