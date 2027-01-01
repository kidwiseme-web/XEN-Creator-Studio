begin;
set local search_path = public, extensions;
create extension if not exists pgtap with schema extensions;
select plan(10);

insert into auth.users (id, email, email_confirmed_at)
values ('10000000-0000-4000-8000-000000000001','a@example.invalid',now()),
       ('10000000-0000-4000-8000-000000000002','b@example.invalid',now());

insert into auth.sessions (id, user_id)
values ('20000000-0000-4000-8000-000000000001','10000000-0000-4000-8000-000000000001'),
       ('20000000-0000-4000-8000-000000000002','10000000-0000-4000-8000-000000000002');

select ok(not has_table_privilege('anon','public.xen_account_profiles','SELECT'), 'Anonymous read has no grant');
select ok(not has_function_privilege('anon','public.xen_set_display_name(text)','EXECUTE'), 'Anonymous RPC has no grant');
select ok(not has_column_privilege('authenticated','public.xen_account_profiles','user_id','UPDATE'), 'Owner column is immutable to the client');
select ok(not has_table_privilege('authenticated','xen_identity_private.account_events','SELECT'), 'Audit events are private');

set local role authenticated;
set local request.jwt.claims = '{"sub":"10000000-0000-4000-8000-000000000001","session_id":"20000000-0000-4000-8000-000000000001","aal":"aal1","role":"authenticated"}';
select is(public.xen_set_display_name('First account'), 'First account', 'A can write its profile');

set local request.jwt.claims = '{"sub":"10000000-0000-4000-8000-000000000002","session_id":"20000000-0000-4000-8000-000000000002","aal":"aal1","role":"authenticated"}';
select is(public.xen_set_display_name('Second account'), 'Second account', 'B can write its profile');
select is((select array_agg(display_name) from public.xen_account_profiles), array['Second account'], 'B cannot read A');

set local request.jwt.claims = '{"sub":"10000000-0000-4000-8000-000000000001","session_id":"20000000-0000-4000-8000-000000000001","aal":"aal1","role":"authenticated"}';
select is((select array_agg(display_name) from public.xen_account_profiles), array['First account'], 'A cannot read B');
with changed as (
    update public.xen_account_profiles set display_name = 'Wrong account'
    where user_id = '10000000-0000-4000-8000-000000000002' returning user_id
) select is((select count(*)::integer from changed), 0, 'A cannot modify B');

reset role;
delete from auth.sessions where id = '20000000-0000-4000-8000-000000000001';
set local role authenticated;
select is((select count(*)::integer from public.xen_account_profiles), 0, 'Revoked A session cannot read protected rows');

reset role;
select * from finish();
rollback;
