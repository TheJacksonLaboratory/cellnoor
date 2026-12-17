alter table cdna add unique (id, library_type, prepared_at);

alter table library add type library_type;

update library set type = cdna.library_type from cdna
where library.cdna_id = cdna.id;

alter table library alter column type set not null,
drop constraint library_cdna_id_cdna_prepared_at_fkey,
add foreign key (cdna_id, type, cdna_prepared_at) references cdna (id, library_type, prepared_at) on update cascade;

drop function populate_library_cdna_timestamps cascade;

create function populate_library_cdna_info() returns trigger language plpgsql as $$
    begin
        select library_type, prepared_at into new.type, new.cdna_prepared_at from cdna where id = new.cdna_id;
        return new;
    end;
$$;

create trigger library_cdna_info before insert or update of cdna_id on library for each row execute function
populate_library_cdna_info();
