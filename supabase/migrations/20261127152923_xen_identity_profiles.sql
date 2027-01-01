-- The Supabase runner owns the transaction and records history atomically.
set local lock_timeout = '5s';
set local statement_timeout = '20s';

create schema xen_identity_private;
revoke all on schema xen_identity_private from public, anon, authenticated;
grant usage on schema xen_identity_private to authenticated;

-- Only the signed provider context identifies the account. Checking the live
-- session row closes the JWT revocation window for this protected surface.
create function xen_identity_private.permits_account()
returns boolean
language sql stable security definer set search_path = ''
as $$
    select exists (
        select 1
        from auth.users u
        join auth.sessions s on s.user_id = u.id
        where u.id = auth.uid()
          and s.id = nullif(auth.jwt() ->> 'session_id', '')::uuid
          and u.email_confirmed_at is not null
          and u.deleted_at is null
          and not coalesce(u.is_anonymous, false)
          and (u.banned_until is null or u.banned_until < pg_catalog.now())
          and (s.not_after is null or s.not_after > pg_catalog.now())
          and (
              auth.jwt() ->> 'aal' = 'aal2'
              or (
                  auth.jwt() ->> 'aal' = 'aal1'
                  and not exists (
                      select 1 from auth.mfa_factors f
                      where f.user_id = u.id and f.status = 'verified'
                  )
              )
          )
    )
$$;

revoke all on function xen_identity_private.permits_account() from public, anon, authenticated;
grant execute on function xen_identity_private.permits_account() to authenticated;

create table public.xen_account_profiles (
    user_id uuid primary key default auth.uid() references auth.users(id) on delete cascade,
    display_name text not null default '' check (
        char_length(display_name) <= 80 and display_name !~ '[[:cntrl:]]'
    )
);
alter table public.xen_account_profiles enable row level security;
revoke all on table public.xen_account_profiles from public, anon, authenticated;
grant select, insert on table public.xen_account_profiles to authenticated;
grant update (display_name) on table public.xen_account_profiles to authenticated;

create policy xen_read_own_profile on public.xen_account_profiles
    for select to authenticated
    using (user_id = (select auth.uid()) and (select xen_identity_private.permits_account()));
create policy xen_create_own_profile on public.xen_account_profiles
    for insert to authenticated
    with check (user_id = (select auth.uid()) and (select xen_identity_private.permits_account()));
create policy xen_update_own_profile on public.xen_account_profiles
    for update to authenticated
    using (user_id = (select auth.uid()) and (select xen_identity_private.permits_account()))
    with check (user_id = (select auth.uid()) and (select xen_identity_private.permits_account()));

create function public.xen_set_display_name(new_display_name text)
returns text
language plpgsql security invoker set search_path = ''
as $$
declare
    saved text;
begin
    if not xen_identity_private.permits_account() then
        raise insufficient_privilege using message = 'A current, authorized session is required';
    end if;
    insert into public.xen_account_profiles (user_id, display_name)
        values (auth.uid(), trim(new_display_name))
        on conflict (user_id) do update set display_name = excluded.display_name
        returning display_name into saved;
    return saved;
end;
$$;
revoke all on function public.xen_set_display_name(text) from public, anon, authenticated;
grant execute on function public.xen_set_display_name(text) to authenticated;

-- This log keeps event type, time and subject only. Owner-provider lifecycle
-- audit and retention are deployment requirements, separate from desktop logs.
create table xen_identity_private.account_events (
    id bigint generated always as identity primary key,
    subject uuid references auth.users(id) on delete set null,
    event text not null check (event = 'profile_written'),
    recorded_at timestamptz not null default pg_catalog.now()
);
alter table xen_identity_private.account_events enable row level security;
revoke all on table xen_identity_private.account_events from public, anon, authenticated;

create function xen_identity_private.record_profile_write()
returns trigger
language plpgsql security definer set search_path = ''
as $$
begin
    insert into xen_identity_private.account_events (subject, event)
        values (new.user_id, 'profile_written');
    return new;
end;
$$;
revoke all on function xen_identity_private.record_profile_write() from public, anon, authenticated;
create trigger xen_profile_write_event
    after insert or update of display_name on public.xen_account_profiles
    for each row execute function xen_identity_private.record_profile_write();
