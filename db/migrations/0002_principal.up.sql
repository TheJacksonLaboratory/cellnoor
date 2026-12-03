-- A principal is anything that acts on the database: a person or a bot_account. `app_user_id()` is always a principal's
-- id, and everything that records who did or owns something references a principal
create table principal (
    id uuid primary key,
    -- Staff see every project, and so everything descending from one (see db/migrations/0031_data-rls.up.sql)
    is_staff boolean not null default false,

    unique (id, is_staff)
);

create type action as enum ('create', 'update', 'delete');

create type resource as enum (
    'institution',
    'person',
    'account',
    'project',
    'specimen',
    'assay_constant_data',
    'reference_data',
    'chromium_experimental_data',
    'chromium_dataset'
);

create table permission (
    principal_id uuid references principal on delete cascade not null,
    action action not null,
    resource resource not null,

    primary key (principal_id, resource, action)
);

-- The `email` field is nullable for the following situation:

-- John Doe signs up with email john.doe@jax.org
-- John Doe leaves The Jackson Laboratory
-- Another person named John Doe signs up. He now has the email "john.doe@jax.org"

-- In this situation, we still want to keep a record of the first John Doe, but that person just doesn't own the email
-- anymore. The first John Doe's email becomes `null`, with john.doe@jax.org now belonging to the new John Doe
create table person (
    id uuid primary key default uuidv7(),
    name case_insensitive_text not null,
    email case_insensitive_text unique,
    -- better-auth only links a person to their account upon sign-in if:
    -- 1. the email returned by the auth provider is the same as an email in this table
    -- 2. email_verified == true
    -- Thus, it's necessary to set email_verified = true so that people who were created with only an email can sign in
    -- and have the correct permissions and projects
    email_verified boolean not null default true,
    institution_id uuid references institution not null,
    is_staff boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    orcid case_insensitive_text unique,

    foreign key (id, is_staff) references principal (id, is_staff) on update cascade on delete cascade
);

-- better-auth infects everything, so this table has to comply with
-- https://better-auth.com/docs/concepts/database#account. Notice that we don't include any of the sensitive fields,
-- and we manually delete them in our auth configuration
create table account (
    id uuid primary key default uuidv7(),
    person_id uuid references person on delete cascade not null,
    auth_provider text not null,
    auth_provider_user_id text not null,
    scope text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),

    unique (auth_provider, auth_provider_user_id)
);

-- It would be nice to use better-auth's built-in utility for "institution-owned API keys", but it doesn't really work
-- with Postgres's row-level security
create table bot_account (
    id uuid primary key default uuidv7() references principal on delete cascade,
    description case_insensitive_text,
    owned_by uuid references person not null default app_user_id(),
    created_at timestamptz not null default now()
);

create function create_principal() returns trigger language plpgsql security definer as $$
    begin
        insert into principal (id) values (new.id);
        return new;
    end;
$$;

create function drop_principal() returns trigger language plpgsql security definer as $$
    begin
        delete from principal where id = old.id;
        return old;
    end;
$$;

create trigger create_principal before insert on person for each row execute function create_principal();
create trigger create_principal before insert on bot_account for each row execute function create_principal();

create trigger drop_principal after delete on person for each row execute function drop_principal();
create trigger drop_principal after delete on bot_account for each row execute function drop_principal();

create table bot_account_access (
    bot_account_id uuid references bot_account on delete cascade not null,
    person_id uuid references person on delete cascade not null,

    primary key (bot_account_id, person_id)
);

-- We don't use better-auth's API keys because they're a bit clunky for our usecase
create table api_key (
    id uuid primary key default uuidv7(),
    description case_insensitive_text,
    hashed_key bytea unique not null,
    owner_id uuid references principal on delete cascade not null,
    created_at timestamptz not null default now(),
    expires_at timestamptz,

    constraint created_before_expires check (created_at <= expires_at)
);
