select
    library,
    (cdna).library_type as library_type
from chromium_library_to_specimen
/* {where} */
group by library, (cdna).library_type
