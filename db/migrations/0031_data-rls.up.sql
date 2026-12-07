-- `security definer` so that it reads `project` and `project_access` without their policies, which call this function
-- and would otherwise recurse into each other
create function current_user_project_ids() returns uuid[] language sql stable security definer as $$
    select array(
        select id from project where created_by = app_user_id()
        union
        select project_id from project_access where principal_id = app_user_id()
    )
$$;

-- A permission is granted on a resource, which is a group of tables. A child table holds rows that hang off an entity,
-- like measurements and preparers, so whoever may update the entity may also insert and delete them
create temp table resource_table (
    resource resource primary key, entity_tables text[] not null, child_tables text[] not null
);

insert into resource_table (resource, entity_tables, child_tables) values
('institution', '{institution}', '{}'),
('person', '{person}', '{}'),
('account', '{account}', '{}'),
('project', '{project}', '{project_access}'),
('specimen', '{specimen}', '{specimen_measurement, committee_approval}'),
(
    'assay_constant_data',
    '{tenx_assay, index_kit, single_index_set, dual_index_set, library_type_specification, multiplexing_tag}',
    '{}'
),
(
    'chromium_experimental_data',
    '{suspension, suspension_pool, chromium_run, cdna, library}',
    '{
        suspension_measurement,
        suspension_preparer,
        suspension_pooling,
        suspension_pool_measurement,
        suspension_pool_preparer,
        gem_well,
        chip_loading,
        cdna_measurement,
        cdna_preparer,
        library_measurement,
        library_preparer
    }'
),
('reference_data', '{reference_package, predesigned_probe_set, custom_probe_set}', '{}'),
(
    'chromium_dataset',
    '{chromium_dataset}',
    '{
        chromium_dataset_raw_file,
        chromium_dataset_parsed_file,
        chromium_dataset_library,
        chromium_dataset_reference_package
    }'
);

-- Everyone reads, and staff write with the permission. The tables skipped here have rules for non-staff too, so their
-- policies are written out after this
do $$
    declare
        r record;
    begin
        for r in
            select
                resource,
                table_name,
                table_name = any(child_tables) as is_child
            from resource_table, unnest(entity_tables || child_tables) as table_name
        loop
            continue when r.table_name in (
                'project', 'project_access', 'specimen', 'specimen_measurement', 'committee_approval'
            );

            execute format(
                $policies$
                    alter table %1$I enable row level security;
                    create policy can_read on %1$I for select using (true);
                    create policy can_create on %1$I for insert with check (
                        (select current_user_is_staff()) and ((select current_user_can('create', %2$L)) %3$s)
                    );
                    create policy can_update on %1$I for update using (
                        (select current_user_is_staff()) and (select current_user_can('update', %2$L))
                    );
                    create policy can_delete on %1$I for delete using (
                        (select current_user_is_staff()) and ((select current_user_can('delete', %2$L)) %3$s)
                    );
                $policies$,
                r.table_name,
                r.resource,
                case
                    when r.is_child then format('or (select current_user_can(%L, %L))', 'update', r.resource)
                    else ''
                end
            );
        end loop;
    end;
$$;

-- We actually don't want reference packages or probe-sets to be updated so that you can't change the reference package
-- to be incorrect for that dataset
drop policy can_update on reference_package;
drop policy can_update on predesigned_probe_set;
drop policy can_update on custom_probe_set;

-- The admin may do anything to every resource
-- noqa: disable=AL03
insert into permission (principal_id, resource, action)
select
    uuid_nil(),
    resource,
    action
from resource_table
cross join unnest('{create, update, delete}'::action[]) as action;
-- noqa: enable=AL03

drop table resource_table;

-- Non-staff only see the projects they are members of and the specimens in them. Every other entity is only ever read
-- through a view that joins it to its specimens (db/migrations/0018_suspension-views.up.sql onwards), so scoping
-- specimens scopes everything downstream of them
alter table project enable row level security;

-- `insert ... returning` checks the new project against this policy, and `current_user_project_ids` can't see a row
-- inserted by the statement calling it, so the creator is checked here too
create policy can_read on project for select using (
    (select current_user_is_staff()) or created_by = app_user_id()
    or id = any((select current_user_project_ids())::uuid[])
);
create policy can_create on project for insert with check (
    (select current_user_can('create', 'project')) and created_by = app_user_id()
);
create policy can_update on project for update using (
    (select current_user_is_staff()) and (select current_user_can('update', 'project'))
);
create policy can_delete on project for delete using (
    (select current_user_is_staff()) and (select current_user_can('delete', 'project'))
);

alter table project_access enable row level security;

-- Any member may add people to a project, but only its creator may remove them
create policy can_read on project_access for select using (
    (select current_user_is_staff()) or project_id = any((select current_user_project_ids())::uuid[])
);
create policy can_create on project_access for insert with check (
    (
        (select current_user_is_staff())
        and ((select current_user_can('create', 'project')) or (select current_user_can('update', 'project')))
    )
    or project_id = any((select current_user_project_ids())::uuid[])
);
create policy can_update on project_access for update using (
    (select current_user_is_staff()) and (select current_user_can('update', 'project'))
);
create policy can_delete on project_access for delete using (
    (
        (select current_user_is_staff())
        and ((select current_user_can('delete', 'project')) or (select current_user_can('update', 'project')))
    )
    or exists (
        select 1 from project
        where id = project_id and created_by = app_user_id()
    )
);

alter table specimen enable row level security;

create policy can_read on specimen for select using (
    (select current_user_is_staff()) or project_id = any((select current_user_project_ids())::uuid[])
);
create policy can_create on specimen for insert with check (
    (select current_user_can('create', 'specimen'))
    and ((select current_user_is_staff()) or project_id = any((select current_user_project_ids())::uuid[]))
);
create policy can_update on specimen for update using (
    (select current_user_is_staff()) and (select current_user_can('update', 'specimen'))
);
create policy can_delete on specimen for delete using (
    (select current_user_is_staff()) and (select current_user_can('delete', 'specimen'))
);

-- `exists (select 1 from specimen ...)` is subject to the policy on `specimen`, so it only finds specimens the user can
-- see. Staff can see every specimen, so their reads skip it

alter table specimen_measurement enable row level security;

create policy can_read on specimen_measurement for select using (
    (select current_user_is_staff())
    or exists (
        select 1 from specimen
        where id = specimen_id
    )
);
create policy can_create on specimen_measurement for insert with check (
    (
        (select current_user_is_staff())
        and ((select current_user_can('create', 'specimen')) or (select current_user_can('update', 'specimen')))
    )
    or (
        ((select current_user_can('create', 'specimen')) or (select current_user_can('update', 'specimen')))
        and exists (
            select 1 from specimen
            where id = specimen_id
        )
    )
);
create policy can_update on specimen_measurement for update using (
    (select current_user_is_staff()) and (select current_user_can('update', 'specimen'))
);
create policy can_delete on specimen_measurement for delete using (
    (select current_user_is_staff())
    and ((select current_user_can('delete', 'specimen')) or (select current_user_can('update', 'specimen')))
);

alter table committee_approval enable row level security;

create policy can_read on committee_approval for select using (
    (select current_user_is_staff())
    or exists (
        select 1 from specimen
        where id = specimen_id
    )
);
create policy can_create on committee_approval for insert with check (
    (
        (select current_user_is_staff())
        and ((select current_user_can('create', 'specimen')) or (select current_user_can('update', 'specimen')))
    )
    or (
        ((select current_user_can('create', 'specimen')) or (select current_user_can('update', 'specimen')))
        and exists (
            select 1 from specimen
            where id = specimen_id
        )
    )
);
create policy can_update on committee_approval for update using (
    (select current_user_is_staff()) and (select current_user_can('update', 'specimen'))
);
create policy can_delete on committee_approval for delete using (
    (select current_user_is_staff())
    and ((select current_user_can('delete', 'specimen')) or (select current_user_can('update', 'specimen')))
);
