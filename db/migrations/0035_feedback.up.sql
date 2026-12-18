create table app_feedback (
    id uuid primary key default uuidv7(),
    created_by uuid references person not null default app_user_id(),
    created_at timestamptz not null default now(),
    feedback text not null
);

alter table app_feedback enable row level security;

create policy can_create on app_feedback for insert with check (created_by = app_user_id());

create policy can_read on app_feedback for select using ((select current_user_is_staff()));

create policy can_delete on app_feedback for delete using ((select current_user_can('delete', 'app_feedback')));

create view app_feedback_detailed with (security_invoker = true) as (
    select
        app_feedback,
        person_public as creator
    from app_feedback join person_public on app_feedback.created_by = person_public.id
);

insert into permission (principal_id, resource, action) values (uuid_nil(), 'app_feedback', 'delete');
