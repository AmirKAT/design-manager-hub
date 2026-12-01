drop table if exists magic_links;

alter table construction_updates
    add column if not exists channel text not null default 'construction';

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'construction_updates_channel_check'
    ) then
        alter table construction_updates
            add constraint construction_updates_channel_check
            check (channel in ('construction', 'design'));
    end if;
end $$;

-- Reviewer account. The password is stored only as an Argon2id hash.
insert into users (id, email, name, password_hash)
values (
    '018f6a10-7c2a-7a11-8b10-0a00000000e1',
    'olhre@test.com',
    'Ollie Hare',
    '$argon2id$v=19$m=19456,t=2,p=1$CoCPktVFt8j16A+CmFKW9Q$SZ3S7eL/sMHo9DKETOSJSQB08xrBuWRAjmMH4IpQsxA'
)
on conflict (email) do update
set name = excluded.name,
    password_hash = excluded.password_hash;

insert into workspaces (id, name)
select '018f6a10-7c2a-7a11-8b10-0a00000000e2', 'Design Manager Hub'
where not exists (select 1 from workspaces);

insert into workspace_members (workspace_id, user_id, role)
select w.id, u.id, 'owner'
from users u
cross join lateral (
    select id from workspaces order by created_at, id limit 1
) w
where u.email = 'olhre@test.com'
on conflict (workspace_id, user_id) do update
set role = excluded.role;
