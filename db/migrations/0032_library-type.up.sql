alter table library add type library_type not null;

alter table library drop constraint library_cdna_id_cdna_prepared_at_fkey;

alter table library add foreign key (cdna_id, type, cdna_prepared_at) references cdna (
    id, library_type, prepared_at
) on update cascade;

drop function populate_library_cdna_timestamps;

create function populate_library_cdna_info() returns trigger language plpgsql as $$
    begin
        select library_type, prepared_at into new.type, new.cdna_prepared_at from cdna where id = new.cdna_id;

        return new;
    end;
$$;

create trigger library_cdna_info before insert or update of cdna_id on library for each row execute function
populate_library_cdna_info();
