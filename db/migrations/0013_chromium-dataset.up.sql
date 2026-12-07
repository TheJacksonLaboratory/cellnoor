create type reference_genome as (
    -- The name passed to `mkref --genome`
    name case_insensitive_text,
    assembly_name case_insensitive_text,
    assembly_accession text,
    annotation_source case_insensitive_text,
    annotation_release case_insensitive_text
);

create type reference_package_provider as enum ('10x Genomics', 'custom');

create table reference_package (
    name case_insensitive_text primary key,
    provider reference_package_provider not null,
    reference_json jsonb not null,
    genomes reference_genome[] not null,
    motifs_url text,
    download_url text,
    build_notes case_insensitive_text,
    source_urls text[],

    -- "genomes" in reference.json is a list for gene expression and ARC packages, but a string for V(D)J packages, and
    -- `[*]` reads both. The names are compared as jsonb because jsonb strings are only equal when they are identical,
    -- whereas `name` has a case-insensitive collation
    constraint genomes_match_reference_json check (
        jsonb_path_query_array(to_jsonb(genomes), '$[*].name')
        = jsonb_path_query_array(reference_json, '$.genomes[*]')
    ),
    constraint source_is_specified check (
        download_url is not null or build_notes is not null or source_urls is not null
    )
);

create type probe_set_panel_type as enum ('predesigned', 'custom');

create type probe_set_header as (
    panel_name case_insensitive_text,
    panel_type probe_set_panel_type,
    reference_genome case_insensitive_text,
    reference_version case_insensitive_text,
    file_format case_insensitive_text
);

create table predesigned_probe_set (
    header probe_set_header not null,
    name case_insensitive_text primary key generated always as ((header).panel_name) stored,
    download_url text not null
);

create table custom_probe_set (
    header probe_set_header not null,
    name case_insensitive_text primary key generated always as ((header).panel_name) stored,
    contents text not null
);

create table chromium_data_processing_pipeline (
    pipeline_name case_insensitive_text not null,
    command case_insensitive_text not null,
    version case_insensitive_text not null,

    primary key (pipeline_name, command, version)
);

-- noqa: disable=AL03
insert into chromium_data_processing_pipeline (pipeline_name, command, version)
select
    'cellranger',
    command,
    version
from
    unnest('{count, multi, vdj}'::text[]) as command,
    unnest('{7.0.0, 7.1.0, 7.2.0, 8.0.0, 8.0.1, 9.0.0, 9.0.1, 10.0.0, 10.1.0}'::text[]) as version
union all
select
    'cellranger-arc',
    'count',
    unnest('{2.0.2, 2.1.0, 2.2.0}'::text[])
union all
select
    'cellranger-atac',
    'count',
    unnest('{2.1.0, 2.2.0}'::text[]);
-- noqa: enable=AL03

create table chromium_dataset (
    id uuid primary key default uuidv7(),
    name case_insensitive_text not null,
    delivered_at timestamptz not null,
    pipeline_name case_insensitive_text not null,
    pipeline_command case_insensitive_text not null,
    pipeline_version case_insensitive_text not null,
    predesigned_probe_set_name case_insensitive_text references predesigned_probe_set,
    custom_probe_set_name case_insensitive_text references custom_probe_set,
    additional_data jsonb,

    unique (id, delivered_at),
    foreign key (pipeline_name, pipeline_command, pipeline_version) references chromium_data_processing_pipeline,

    constraint custom_probe_set_with_predesigned_probe_set check (
        (custom_probe_set_name is null) or (predesigned_probe_set_name is not null)
    )
);

create table chromium_dataset_reference_package (
    dataset_id uuid references chromium_dataset on delete cascade not null,
    reference_package_name case_insensitive_text references reference_package not null,
    primary key (dataset_id, reference_package_name)
);

-- We don't actually store the content of the files in the database, just the path, so we can do permissions checks.
-- The actual files are stored on the server and served statically by caddy :)
create table chromium_dataset_raw_file (
    dataset_id uuid references chromium_dataset on delete cascade not null,
    path case_insensitive_text not null,
    sha256_hash bytea not null,
    primary key (dataset_id, path)
);

-- Some files can be parsed into JSON, so we store those
create table chromium_dataset_parsed_file (
    dataset_id uuid not null,
    path case_insensitive_text not null,
    data jsonb not null,
    primary key (dataset_id, path),
    foreign key (dataset_id, path) references chromium_dataset_raw_file on delete cascade
);

create table chromium_dataset_library (
    dataset_id uuid not null,
    dataset_delivered_at timestamptz not null,
    library_id uuid not null,
    library_prepared_at timestamptz not null,
    primary key (dataset_id, library_id),

    foreign key (dataset_id, dataset_delivered_at) references chromium_dataset (
        id, delivered_at
    ) on update cascade on delete cascade,
    foreign key (library_id, library_prepared_at) references library (id, prepared_at) on update cascade,

    constraint delivered_after_library_prepared check (dataset_delivered_at >= library_prepared_at)
);

create function populate_chromium_dataset_library_timestamps() returns trigger language plpgsql as $$
    begin
        select delivered_at into new.dataset_delivered_at from chromium_dataset where id = new.dataset_id;
        select prepared_at into new.library_prepared_at from library where id = new.library_id;

        return new;
    end;
$$;

create trigger chromium_dataset_library_timestamps
before insert or update of dataset_id, library_id on chromium_dataset_library
for each row execute function populate_chromium_dataset_library_timestamps();
